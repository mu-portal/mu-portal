# Epics, formulas, molecules, custom types and custom fields

`features_test.py` wrote this file. Each block is one command and what it printed.


## 1. An imported plan is an epic, and beads reads an epic with children as a molecule

```console
[repo owner]$ bd mol progress gh-549
Molecule: gh-549 (Plan: Phase 2 changes)
Progress: 81 / 100 (81.0%)
[exit 0]
```

```console
[repo owner]$ bd epic status --eligible-only
✓ gh-1210 Plan: Phase 2 changes, part 2
   Progress: 3/3 children closed (100%)
   Eligible for closure
✓ gh-192 Follow-ups: test-harness cleanup in the mu-cli tests
   Progress: 6/6 children closed (100%)
   Eligible for closure
[exit 0]
```

```console
[repo owner]$ bd mol stale
ℹ Molecules with all children closed (review scope before closing):
  gh-1210  Plan: Phase 2 changes, part 2  (3/3)
       → Close with: bd close gh-1210
  gh-192  Follow-ups: test-harness cleanup in the mu-cli tests  (6/6)
       → Close with: bd close gh-192
Total: 2 stale
[exit 0]
```


## 2. The waves of a plan

The analysis reads only the blockers. It does not read the status, so it also lists a deferred item.

```console
[repo owner]$ bd swarm validate gh-549
📊 Ready Fronts (waves of parallel work):
   Wave 1: 18 issues
      • gh-346: Change: world-edit
      • gh-378: Client: keep the unsent draft of each world, and sync it to the other clients when idle
      • gh-449: Change: the world tabs of a surface: keep, drop and order
      • gh-485: Built-in client theme follows the brand palette
      • gh-579: Traces do not cover the client or most entry and exit points
      • gh-59: Change: rules
      • gh-640: Change: pictures through Pueblo
      • gh-641: Change: pictures through MXP
      • gh-642: Change: pictures through GMCP
      • gh-645: Change: pictures from any URL, by the content type and the page
      • gh-772: Change: direct-tls-listener
      • gh-886: Change: the world tabs as a column
      • gh-887: Change: a world tab shows the unseen activity of each stream
      • gh-892: Change: a person gives a client command a second name with an [aliases] table
      • gh-907: Change: the id of a block
      • gh-932: Change: the search view shows only the lines of the streams of one pane
      • gh-979: Change: one pass over the default keys and the ease of use of the client
      • gh-987: Change: each place shows its main keys
   Wave 2: 1 issues
      • gh-347: Change: world form in the terminal client
📈 Summary:
   Estimated worker-sessions: 19
   Max parallelism: 18
   Total waves: 2
⚠ Warnings:
   • gh-296 depends on gh-290 (outside epic)
   • gh-485 depends on gh-259 (outside epic)
   • gh-538 depends on gh-625 (outside epic)
   • gh-539 depends on gh-625 (outside epic)
   • gh-542 depends on gh-625 (outside epic)
   • gh-543 depends on gh-625 (outside epic)
   • gh-653 depends on gh-652 (outside epic)
   • gh-905 depends on gh-749 (outside epic)
   • gh-923 depends on gh-968 (outside epic)
   • gh-1179 (CI: the tests with a slow connect run in a job of their own) has no dependencies - should it depend on implementation?
   • gh-1130 (Spec: bring four scenarios in line with the tests of the follow-ups) has no dependencies - should it depend on implementation?
   • gh-1131 (Tests of the repository configuration need no Rust: sort them, move what stays to pytest) has no dependencies - should it depend on implementation?
✓ Swarmable: YES
[exit 0]
```


## 3. Ready work of one plan

```console
[repo owner]$ bd undefer gh-907 gh-449 gh-645
* Undeferred gh-907 (now open)
* Undeferred gh-449 (now open)
* Undeferred gh-645 (now open)
[exit 0]
```

```console
[repo owner]$ bd ready --parent gh-549 --plain
📋 Ready work (3 issues with no active blockers):
1. [P1] [change] gh-645: Change: pictures from any URL, by the content type and the page
2. [P4] [change] gh-449: Change: the world tabs of a surface: keep, drop and order
3. [P4] [change] gh-907: Change: the id of a block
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
  gh-192  Follow-ups: test-harness cleanup in the mu-cli tests  (6/6)
       → Close with: bd close gh-192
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
  gh-1210  Plan: Phase 2 changes, part 2  (3/3)
       → Close with: bd close gh-1210
  gh-192  Follow-ups: test-harness cleanup in the mu-cli tests  (6/6)
       → Close with: bd close gh-192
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
[repo owner]$ bd mol bond mu-change gh-907 --ref life --type parallel --var change=block-id
✓ Bonded: mu-change + gh-907
  Result: gh-907 (compound_molecule)
  Spawned: 8 issues
[exit 0]
```

```console
[repo owner]$ bd children gh-907
○ gh-907 P4 Change: the id of a block
└── ○ gh-907.life P2 mu-change
    ├── ○ gh-907.life.apply P2 Apply block-id
    ├── ○ gh-907.life.archive P2 Archive block-id
    ├── ○ gh-907.life.audit P2 Run the tracking audit after the archive of block-id
    ├── ⊘ gh-907.life.merge P2 Merge the pull request of block-id
    ├── ○ gh-907.life.plan-review P2 Review the plan of block-id
    └── ○ gh-907.life.propose P2 Propose block-id
--------------------------------------------------------------------------------
Total: 8 issues (8 open, 0 in progress)
Status: ○ open  ◐ in_progress  ● blocked  ✓ closed  ❄ deferred  ⊘ gated (open gate; not in bd ready)
Priority: P0–P4 (label only; not a status icon)
[exit 0]
```

```console
[repo owner]$ bd ready --plain --exclude-type epic
📋 Ready work (4 issues with no active blockers):
1. [P1] [change] gh-645: Change: pictures from any URL, by the content type and the page
2. [P2] [task] gh-907.life.propose: Propose block-id
3. [P4] [change] gh-449: Change: the world tabs of a surface: keep, drop and order
4. [P4] [change] gh-907: Change: the id of a block
[exit 0]
```


## 7. An agent works through the steps

A step with an open gate cannot be claimed.

```console
[repo agent-a]$ bd update gh-907.life.propose --claim
✓ Updated issue: gh-907.life.propose — Propose block-id
[exit 0]
```

```console
[repo agent-a]$ bd close gh-907.life.propose --reason "the proposal is written"
✓ Closed gh-907.life.propose — Propose block-id: the proposal is written
[exit 0]
```

```console
[repo agent-a]$ bd close gh-907.life.plan-review --reason "the plan review passed"
✓ Closed gh-907.life.plan-review — Review the plan of block-id: the plan review passed
[exit 0]
```

```console
[repo agent-a]$ bd close gh-907.life.apply --reason "pull request 1290 is open"
✓ Closed gh-907.life.apply — Apply block-id: pull request 1290 is open
[exit 0]
```

```console
[repo agent-a]$ bd update gh-907.life.merge --claim
cannot claim blocked issue: gh-907.life.merge is blocked by [gh-907.life.gate-merge] (use --force to override)
[exit 1]
```


## 8. The gate reads the pull request

`bd gate check` runs `gh pr view` one time for each open gate of this type. It closes the gate after the merge.

```console
[repo agent-a]$ bd update gh-907.life.gate-merge --await-id 1290 --set-metadata repo=mu-portal/mu-portal
✓ Updated issue: gh-907.life.gate-merge — Gate: gh:pr
[exit 0]
```

```console
[repo owner]$ bd gate check --type gh:pr
✓ gh-907.life.gate-merge: resolved - PR 'ci: cache the dependencies of the current build profile on macOS' was merged
Checked 1 gates: 1 resolved, 0 escalated, 0 errors
[exit 0]
```

```console
[repo owner]$ bd mol ready --gated
 Molecules ready for gate-resume dispatch (1):
1. gh-549: Plan: Phase 2 changes
   Gate closed: gh-907.life.gate-merge (gh:pr)
   Ready step: gh-907.life.merge - Merge the pull request of block-id
To dispatch a molecule, assign its ready step to an agent:
  bd assign gh-907.life.merge <agent>
[exit 0]
```

```console
[repo owner]$ bd mol current gh-907
You're working on molecule gh-907
  Change: the id of a block
  [ready] gh-907.life: mu-change
  [done] gh-907.life.gate-merge: Gate: gh:pr
  [done] gh-907.life.propose: Propose block-id
  [done] gh-907.life.apply: Apply block-id
  [pending] gh-907.life.archive: Archive block-id
  [pending] gh-907.life.audit: Run the tracking audit after the archive of block-id
  [done] gh-907.life.plan-review: Review the plan of block-id
  [ready] gh-907.life.merge: Merge the pull request of block-id
Progress: 4/8 steps complete
Next ready: gh-907.life - mu-change
  Start with: bd update gh-907.life --claim
💡 Run bd show gh-907.life to see detailed instructions.
[exit 0]
```


## 9. The change cannot close while a step is open

```console
[repo owner]$ bd close gh-907 --reason early
cannot close gh-907: 1 open child issue(s); close children first or use --force to override
[exit 1]
```

```console
[repo agent-a]$ bd close gh-907.life.merge gh-907.life.archive --reason done
✓ Closed gh-907.life.merge — Merge the pull request of block-id: done
✓ Closed gh-907.life.archive — Archive block-id: done
[exit 0]
```

```console
[repo agent-a]$ bd close gh-907.life.audit --reason "no gaps"
✓ Closed gh-907.life.audit — Run the tracking audit after the archive of block-id: no gaps
[exit 0]
```

```console
[repo agent-a]$ bd close gh-907.life --reason "each step is done"
✓ Closed gh-907.life — mu-change: each step is done
[exit 0]
```

```console
[repo owner]$ bd close gh-907 --reason "merged: pull request 1290"
✓ Closed gh-907 — Change: the id of a block: merged: pull request 1290
[exit 0]
```


## 10. A wisp is a molecule that does not sync

The export for the views does not hold it.

```console
[repo owner]$ bd mol wisp mu-change --var change=audit-round
  Root issue: mu-wisp-uig
  Phase: vapor (ephemeral, not synced via git)
Next steps:
  bd close mu-wisp-uig.<step>       # Complete steps
  bd mol squash mu-wisp-uig         # Condense to digest (promotes to persistent)
  bd mol burn mu-wisp-uig           # Discard without creating digest
[exit 0]
```

```text
lines of `bd export` that name audit-round: 0
```


## 11. A formula from a plan that exists

```console
[repo owner]$ bd mol distill gh-1210 phase-plan --dry-run
Dry run: would distill 3 steps from gh-1210 into formula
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
[repo owner]$ bd update gh-449 --set-metadata order=abc
Error updating gh-449: metadata schema violation: metadata.order: expected int, got string
[exit 1]
```

```console
[repo owner]$ bd update gh-449 --set-metadata surface=phone
Error updating gh-449: metadata schema violation: metadata.surface: value "phone" is not one of: [server tui web docs]
[exit 1]
```

```console
[repo owner]$ bd update gh-449 --set-metadata surface=tui --set-metadata pr=1300
✓ Updated issue: gh-449 — Change: the world tabs of a surface: keep, drop and order
[exit 0]
```

```console
[repo owner]$ bd list --metadata-field surface=tui --flat
○ gh-449 [P4] [change] [enhancement kind:change phase:2 theme:surfaces] - Change: the world tabs of a surface: keep, drop and order (parent: gh-549)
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
[repo owner]$ bd update gh-449 --spec-id openspec/changes/world-tabs
✓ Updated issue: gh-449 — Change: the world tabs of a surface: keep, drop and order
[exit 0]
```

```console
[repo owner]$ bd list --spec openspec/changes/ --flat
○ gh-449 [P4] [change] [enhancement kind:change phase:2 theme:surfaces] - Change: the world tabs of a surface: keep, drop and order (parent: gh-549)
[exit 0]
```


## 14. Required sections for a custom type

```console
[repo owner]$ bd config set lint.sections.change "Why, What Changes"
Set lint.sections.change = Why, What Changes (in config.yaml)
[exit 0]
```

```console
[repo owner]$ bd lint gh-449 gh-645
Template warnings (2 issues, 4 warnings):
gh-449 [change]: Change: the world tabs of a surface: keep, drop and order
  ⚠ Missing: ## Why
  ⚠ Missing: ## What Changes
gh-645 [change]: Change: pictures from any URL, by the content type and the page
  ⚠ Missing: ## Why
  ⚠ Missing: ## What Changes
[exit 1]
```
