# Epics, formulas, molecules, custom types and custom fields

`features_test.py` wrote this file. Each block is one command and what it printed.


## 1. An imported plan is an epic, and beads reads an epic with children as a molecule

```console
[repo owner]$ bd mol progress mu-549
Molecule: mu-549 (Plan: Phase 2 changes)
Progress: 81 / 100 (81.0%)
[exit 0]
```

```console
[repo owner]$ bd epic status --eligible-only
✓ mu-1210 Plan: Phase 2 changes, part 2
   Progress: 3/3 children closed (100%)
   Eligible for closure
✓ mu-192 Follow-ups: test-harness cleanup in the mu-cli tests
   Progress: 6/6 children closed (100%)
   Eligible for closure
[exit 0]
```

```console
[repo owner]$ bd mol stale
ℹ Molecules with all children closed (review scope before closing):
  mu-1210  Plan: Phase 2 changes, part 2  (3/3)
       → Close with: bd close mu-1210
  mu-192  Follow-ups: test-harness cleanup in the mu-cli tests  (6/6)
       → Close with: bd close mu-192
Total: 2 stale
[exit 0]
```


## 2. The waves of a plan

The analysis reads only the blockers. It does not read the status, so it also lists a deferred item.

```console
[repo owner]$ bd swarm validate mu-549
📊 Ready Fronts (waves of parallel work):
   Wave 1: 18 issues
      • mu-346: Change: world-edit
      • mu-378: Client: keep the unsent draft of each world, and sync it to the other clients when idle
      • mu-449: Change: the world tabs of a surface: keep, drop and order
      • mu-485: Built-in client theme follows the brand palette
      • mu-579: Traces do not cover the client or most entry and exit points
      • mu-59: Change: rules
      • mu-640: Change: pictures through Pueblo
      • mu-641: Change: pictures through MXP
      • mu-642: Change: pictures through GMCP
      • mu-645: Change: pictures from any URL, by the content type and the page
      • mu-772: Change: direct-tls-listener
      • mu-886: Change: the world tabs as a column
      • mu-887: Change: a world tab shows the unseen activity of each stream
      • mu-892: Change: a person gives a client command a second name with an [aliases] table
      • mu-907: Change: the id of a block
      • mu-932: Change: the search view shows only the lines of the streams of one pane
      • mu-979: Change: one pass over the default keys and the ease of use of the client
      • mu-987: Change: each place shows its main keys
   Wave 2: 1 issues
      • mu-347: Change: world form in the terminal client
📈 Summary:
   Estimated worker-sessions: 19
   Max parallelism: 18
   Total waves: 2
⚠ Warnings:
   • mu-296 depends on mu-290 (outside epic)
   • mu-485 depends on mu-259 (outside epic)
   • mu-538 depends on mu-625 (outside epic)
   • mu-539 depends on mu-625 (outside epic)
   • mu-542 depends on mu-625 (outside epic)
   • mu-543 depends on mu-625 (outside epic)
   • mu-653 depends on mu-652 (outside epic)
   • mu-905 depends on mu-749 (outside epic)
   • mu-923 depends on mu-968 (outside epic)
   • mu-1131 (Tests of the repository configuration need no Rust: sort them, move what stays to pytest) has no dependencies - should it depend on implementation?
   • mu-1179 (CI: the tests with a slow connect run in a job of their own) has no dependencies - should it depend on implementation?
   • mu-1130 (Spec: bring four scenarios in line with the tests of the follow-ups) has no dependencies - should it depend on implementation?
✓ Swarmable: YES
[exit 0]
```


## 3. Ready work of one plan

```console
[repo owner]$ bd undefer mu-907 mu-449 mu-645
* Undeferred mu-907 (now open)
* Undeferred mu-449 (now open)
* Undeferred mu-645 (now open)
[exit 0]
```

```console
[repo owner]$ bd ready --parent mu-549 --plain
📋 Ready work (3 issues with no active blockers):
1. [P1] [change] mu-645: Change: pictures from any URL, by the content type and the page
2. [P4] [change] mu-449: Change: the world tabs of a surface: keep, drop and order
3. [P4] [change] mu-907: Change: the id of a block
💡 Tip: Install the beads plugin for automatic workflow context, or run 'bd setup claude' for CLI-only mode
[exit 0]
```


## 4. The epic views read only the type epic

A parent of the custom type `change` with one closed child is not in the list. The same parent as an epic is.

```console
[repo owner]$ bd create "A parent of the type change" -t change --id mu-t1 -p 3 --silent
mu-t1
[exit 0]
```

```console
[repo owner]$ bd create "Its one child" -t task --parent mu-t1 -p 3 --silent
mu-t1.1
[exit 0]
```

```console
[repo owner]$ bd close mu-t1.1 --reason done
✓ Closed mu-t1.1 — Its one child: done
[exit 0]
```

```console
[repo owner]$ bd mol stale
  mu-192  Follow-ups: test-harness cleanup in the mu-cli tests  (6/6)
       → Close with: bd close mu-192
Total: 2 stale
[exit 0]
```

```console
[repo owner]$ bd update mu-t1 --type epic
✓ Updated issue: mu-t1 — A parent of the type change
[exit 0]
```

```console
[repo owner]$ bd mol stale
ℹ Molecules with all children closed (review scope before closing):
  mu-1210  Plan: Phase 2 changes, part 2  (3/3)
       → Close with: bd close mu-1210
  mu-192  Follow-ups: test-harness cleanup in the mu-cli tests  (6/6)
       → Close with: bd close mu-192
  mu-t1  A parent of the type change  (1/1)
       → Close with: bd close mu-t1
Total: 3 stale
[exit 0]
```


## 5. A formula for the life of one change

The file is `formulas/mu-change.formula.toml`. A formula is a file in the tree of git, so a pull request reviews it.

```console
[repo owner]$ bd formula show mu-change
📋 mu-change
   Type: workflow
   Description: The life of one OpenSpec change, from the proposal to the archive
   Source: <work>/repo/.beads/formulas/mu-change.formula.toml
📝 Variables:
   {{change}}: The name of the OpenSpec change folder [required, pattern="^[a-z0-9-]+$"]
   {{phase}}: The number of the phase [default="2", enum=[0,1,2,3,4,5]]
🌲 Steps (6):
   ├── propose: Propose {{change}}
   ├── plan-review: Review the plan of {{change}} [needs: propose]
   ├── apply: Apply {{change}} [needs: plan-review]
   ├── merge: Merge the pull request of {{change}} [needs: apply]
   ├── archive: Archive {{change}} [needs: merge]
   └── audit: Run the tracking audit after the archive of {{change}} (chore) [needs: archive]
[exit 0]
```

```console
[repo owner]$ bd mol pour mu-change --var change=Block_ID --dry-run
Error: formula "mu-change": variable validation failed:
  - variable "change": value "Block_ID" does not match pattern "^[a-z0-9-]+$"
[exit 1]
```


## 6. The formula becomes steps under the imported change

The steps get ids that a person can read.

```console
[repo owner]$ bd mol bond mu-change mu-907 --ref life --type parallel --var change=block-id
✓ Bonded: mu-change + mu-907
  Result: mu-907 (compound_molecule)
  Spawned: 8 issues
[exit 0]
```

```console
[repo owner]$ bd children mu-907
○ mu-907 P4 Change: the id of a block
└── ○ mu-907.life P2 mu-change
    ├── ○ mu-907.life.apply P2 Apply block-id
    ├── ○ mu-907.life.archive P2 Archive block-id
    ├── ○ mu-907.life.audit P2 Run the tracking audit after the archive of block-id
    ├── ⊘ mu-907.life.merge P2 Merge the pull request of block-id
    ├── ○ mu-907.life.plan-review P2 Review the plan of block-id
    └── ○ mu-907.life.propose P2 Propose block-id
--------------------------------------------------------------------------------
Total: 8 issues (8 open, 0 in progress)
Status: ○ open  ◐ in_progress  ● blocked  ✓ closed  ❄ deferred  ⊘ gated (open gate; not in bd ready)
Priority: P0–P4 (label only; not a status icon)
[exit 0]
```

```console
[repo owner]$ bd ready --plain --exclude-type epic
📋 Ready work (4 issues with no active blockers):
1. [P1] [change] mu-645: Change: pictures from any URL, by the content type and the page
2. [P2] [task] mu-907.life.propose: Propose block-id
3. [P4] [change] mu-449: Change: the world tabs of a surface: keep, drop and order
4. [P4] [change] mu-907: Change: the id of a block
[exit 0]
```


## 7. An agent works through the steps

A step with an open gate cannot be claimed.

```console
[repo agent-a]$ bd update mu-907.life.propose --claim
✓ Updated issue: mu-907.life.propose — Propose block-id
[exit 0]
```

```console
[repo agent-a]$ bd close mu-907.life.propose --reason "the proposal is written"
✓ Closed mu-907.life.propose — Propose block-id: the proposal is written
[exit 0]
```

```console
[repo agent-a]$ bd close mu-907.life.plan-review --reason "the plan review passed"
✓ Closed mu-907.life.plan-review — Review the plan of block-id: the plan review passed
[exit 0]
```

```console
[repo agent-a]$ bd close mu-907.life.apply --reason "pull request 1290 is open"
✓ Closed mu-907.life.apply — Apply block-id: pull request 1290 is open
[exit 0]
```

```console
[repo agent-a]$ bd update mu-907.life.merge --claim
cannot claim blocked issue: mu-907.life.merge is blocked by [mu-907.life.gate-merge] (use --force to override)
[exit 1]
```


## 8. The gate reads the pull request

`bd gate check` runs `gh pr view` one time for each open gate of this type. It closes the gate after the merge.

```console
[repo agent-a]$ bd update mu-907.life.gate-merge --await-id 1290 --set-metadata repo=mu-portal/mu-portal
✓ Updated issue: mu-907.life.gate-merge — Gate: gh:pr
[exit 0]
```

```console
[repo owner]$ bd gate check --type gh:pr
✓ mu-907.life.gate-merge: resolved - PR 'ci: cache the dependencies of the current build profile on macOS' was merged
Checked 1 gates: 1 resolved, 0 escalated, 0 errors
[exit 0]
```

```console
[repo owner]$ bd mol ready --gated
 Molecules ready for gate-resume dispatch (1):
1. mu-549: Plan: Phase 2 changes
   Gate closed: mu-907.life.gate-merge (gh:pr)
   Ready step: mu-907.life.merge - Merge the pull request of block-id
To dispatch a molecule, assign its ready step to an agent:
  bd assign mu-907.life.merge <agent>
[exit 0]
```

```console
[repo owner]$ bd mol current mu-907
You're working on molecule mu-907
  Change: the id of a block
  [ready] mu-907.life: mu-change
  [done] mu-907.life.gate-merge: Gate: gh:pr
  [done] mu-907.life.propose: Propose block-id
  [done] mu-907.life.apply: Apply block-id
  [pending] mu-907.life.archive: Archive block-id
  [pending] mu-907.life.audit: Run the tracking audit after the archive of block-id
  [done] mu-907.life.plan-review: Review the plan of block-id
  [ready] mu-907.life.merge: Merge the pull request of block-id
Progress: 4/8 steps complete
Next ready: mu-907.life - mu-change
  Start with: bd update mu-907.life --claim
💡 Run bd show mu-907.life to see detailed instructions.
[exit 0]
```


## 9. The change cannot close while a step is open

```console
[repo owner]$ bd close mu-907 --reason early
cannot close mu-907: 1 open child issue(s); close children first or use --force to override
[exit 1]
```

```console
[repo agent-a]$ bd close mu-907.life.merge mu-907.life.archive --reason done
✓ Closed mu-907.life.merge — Merge the pull request of block-id: done
✓ Closed mu-907.life.archive — Archive block-id: done
[exit 0]
```

```console
[repo agent-a]$ bd close mu-907.life.audit --reason "no gaps"
✓ Closed mu-907.life.audit — Run the tracking audit after the archive of block-id: no gaps
[exit 0]
```

```console
[repo agent-a]$ bd close mu-907.life --reason "each step is done"
✓ Closed mu-907.life — mu-change: each step is done
[exit 0]
```

```console
[repo owner]$ bd close mu-907 --reason "merged: pull request 1290"
✓ Closed mu-907 — Change: the id of a block: merged: pull request 1290
[exit 0]
```


## 10. A wisp is a molecule that does not sync

The export for the views does not hold it.

```console
[repo owner]$ bd mol wisp mu-change --var change=audit-round
  Root issue: mu-wisp-7ep
  Phase: vapor (ephemeral, not synced via git)
Next steps:
  bd close mu-wisp-7ep.<step>       # Complete steps
  bd mol squash mu-wisp-7ep         # Condense to digest (promotes to persistent)
  bd mol burn mu-wisp-7ep           # Discard without creating digest
[exit 0]
```

```text
lines of `bd export` that name audit-round: 0
```


## 11. A formula from a plan that exists

```console
[repo owner]$ bd mol distill mu-1210 phase-plan --dry-run
Dry run: would distill 3 steps from mu-1210 into formula
Formula: phase-plan
Output: <work>/repo/.beads/formulas/phase-plan.formula.json
Structure:
├── change-the-build-computes-the-development-version-from-the-change-notes: Change: the build computes the development version from the change notes (change)
├── dev-make-the-git-hooks-cheap-and-leave-the-full-checks-to-ci: Dev: make the git hooks cheap, and leave the full checks to CI (change)
└── dev-let-entire-track-the-running-work-its-review-findings-and-its-sessions: Dev: let Entire track the running work, its review findings and its sessions (change)
[exit 0]
```


## 12. A schema for the custom fields

The fields are keys of the metadata. This text is added to `.beads/config.yaml`:

```yaml
validation:
  metadata:
    mode: error
    fields:
      order:
        type: int
        min: 1
      pr:
        type: int
        min: 1
      surface:
        type: enum
        values: [server, tui, web, docs]
```

```console
[repo owner]$ bd update mu-449 --set-metadata order=abc
Error updating mu-449: metadata schema violation: metadata.order: expected int, got string
[exit 1]
```

```console
[repo owner]$ bd update mu-449 --set-metadata surface=phone
Error updating mu-449: metadata schema violation: metadata.surface: value "phone" is not one of: [server tui web docs]
[exit 1]
```

```console
[repo owner]$ bd update mu-449 --set-metadata surface=tui --set-metadata pr=1300
✓ Updated issue: mu-449 — Change: the world tabs of a surface: keep, drop and order
[exit 0]
```

```console
[repo owner]$ bd list --metadata-field surface=tui --flat
○ mu-449 [P4] [change] [enhancement kind:change phase:2 theme:surfaces] - Change: the world tabs of a surface: keep, drop and order (parent: mu-549)
[exit 0]
```

```text
A filter reads only a key of the top level.
items with the key gh: 596
items with gh.status=Parked: 0
items with order=1: 26
```


## 13. The link of an item to its OpenSpec change

```console
[repo owner]$ bd update mu-449 --spec-id openspec/changes/world-tabs
✓ Updated issue: mu-449 — Change: the world tabs of a surface: keep, drop and order
[exit 0]
```

```console
[repo owner]$ bd list --spec openspec/changes/ --flat
○ mu-449 [P4] [change] [enhancement kind:change phase:2 theme:surfaces] - Change: the world tabs of a surface: keep, drop and order (parent: mu-549)
[exit 0]
```


## 14. Required sections for a custom type

```console
[repo owner]$ bd config set lint.sections.change "Why, What Changes"
Set lint.sections.change = Why, What Changes (in config.yaml)
[exit 0]
```

```console
[repo owner]$ bd lint mu-449 mu-645
Template warnings (2 issues, 4 warnings):
mu-449 [change]: Change: the world tabs of a surface: keep, drop and order
  ⚠ Missing: ## Why
  ⚠ Missing: ## What Changes
mu-645 [change]: Change: pictures from any URL, by the content type and the page
  ⚠ Missing: ## Why
  ⚠ Missing: ## What Changes
[exit 1]
```
