# The daily flow in beads, on the imported data

`demo.py` wrote this file. Each block is one command and what it printed.


## 1. The overview after the import

```console
[owner]$ uv run --script ./views.py overview
596 beads, 247 not closed
by status: deferred 232, open 15
by type:   task 117, change 45, bug 18, feature 17, epic 15, idea 15, decision 8, chore 7, spike 5
by phase:  no phase 180, phase:2 47, phase:3 8, phase:4 5, phase:5 7

In work:

Ready (chosen, not started, no open blocker):

Chosen or in work, and blocked:

Phase 2: 19 of 103 changes left in its plans
  next: mu-907    P4 deferred    Change: the id of a block
  then: mu-449    P4 deferred    Change: the world tabs of a surface: keep, drop and order
  then: mu-645    P1 deferred    Change: pictures from any URL, by the content type and the page
  then: mu-378    P4 deferred    Client: keep the unsent draft of each world, and sync it to the other 
  then: mu-346    P1 deferred    Change: world-edit
Phase 3: 0 of 0 changes left in its plans
  next: none
Phase 4: 0 of 0 changes left in its plans
  next: none
Phase 5: 0 of 0 changes left in its plans
  next: none
[exit 0]
```


## 2. The owner chooses the next items

```console
[owner]$ bd undefer mu-907 mu-449
* Undeferred mu-907 (now open)
* Undeferred mu-449 (now open)
[exit 0]
```

```console
[owner]$ bd priority mu-907 1
✓ Set priority of mu-907 — Change: the id of a block to P1
[exit 0]
```

```console
[owner]$ bd ready --plain --exclude-type epic
📋 Ready work (2 issues with no active blockers):

1. [P1] [change] mu-907: Change: the id of a block
2. [P4] [change] mu-449: Change: the world tabs of a surface: keep, drop and order


💡 Tip: Install the beads plugin for automatic workflow context, or run 'bd setup claude' for CLI-only mode
[exit 0]
```


## 3. An agent claims an item

```console
[agent-a]$ bd update mu-907 --claim
✓ Updated issue: mu-907 — Change: the id of a block
[exit 0]
```


## A second agent cannot claim the same item

```console
[agent-b]$ bd update mu-907 --claim
Error updating mu-907: issue already claimed by agent-a
[exit 1]
```


## The second agent takes the next ready item in one step

```console
[agent-b]$ bd ready --claim --exclude-type epic
✓ Claimed issue: mu-449 — Change: the world tabs of a surface: keep, drop and order
[exit 0]
```

```console
[owner]$ bd list --status in_progress --flat
◐ mu-907 [P1] [change] @agent-a [kind:change phase:2 theme:surfaces] - Change: the id of a block (parent: mu-549)
◐ mu-449 [P4] [change] @agent-b [enhancement kind:change phase:2 theme:surfaces] - Change: the world tabs of a surface: keep, drop and order (parent: mu-549)
[exit 0]
```


## 4. The pull request opens

```console
[agent-a]$ bd update mu-907 --status in_review --set-metadata pr=1300
✓ Updated issue: mu-907 — Change: the id of a block
[exit 0]
```


## 5. A review defers a row to a follow-up

```console
[agent-a]$ bd create "The id of a block is not checked on restore" -t task -l kind:followup,phase:2 -p 4 -s deferred --deps discovered-from:mu-907 -d "A row that the review of the change deferred." --id mu-demo1
✓ Created issue: mu-demo1 — The id of a block is not checked on restore
  Priority: P4
  Status: deferred
[exit 0]
```

```console
[owner]$ bd show mu-demo1
❄ mu-demo1 · The id of a block is not checked on restore   [P4 · DEFERRED]
Created by: agent-a · Type: task
Created: 2027-01-02 · Updated: 2027-01-02

DESCRIPTION

  A row that the review of the change deferred.                               



LABELS: kind:followup, phase:2

DISCOVERED FROM
  ◊ ◇ mu-907: Change: the id of a block P1
[exit 0]
```


## 6. The merge closes the item

```console
[owner]$ bd close mu-907 --reason "merged: pull request 1300"
✓ Closed mu-907 — Change: the id of a block: merged: pull request 1300
[exit 0]
```

```console
[owner]$ uv run --script ./views.py next
Phase 2: 18 of 103 changes left in its plans
  next: mu-449    P4 in_progress Change: the world tabs of a surface: keep, drop and order @agent-b
  then: mu-645    P1 deferred    Change: pictures from any URL, by the content type and the page
  then: mu-378    P4 deferred    Client: keep the unsent draft of each world, and sync it to the other 
  then: mu-346    P1 deferred    Change: world-edit
  then: mu-347    P2 deferred    Change: world form in the terminal client (blocked by mu-346)
Phase 3: 0 of 0 changes left in its plans
  next: none
Phase 4: 0 of 0 changes left in its plans
  next: none
Phase 5: 0 of 0 changes left in its plans
  next: none
[exit 0]
```


## 7. A blocker holds an item back

```console
[owner]$ bd undefer mu-346 mu-347
* Undeferred mu-346 (now open)
* Undeferred mu-347 (now open)
[exit 0]
```

```console
[owner]$ bd ready --plain --exclude-type epic
📋 Ready work (1 issues with no active blockers):

1. [P1] [change] mu-346: Change: world-edit
[exit 0]
```


## An agent cannot claim a blocked item

```console
[agent-b]$ bd update mu-347 --claim
cannot claim blocked issue: mu-347 is blocked by [mu-346] (use --force to override)
[exit 1]
```

```console
[owner]$ bd close mu-346 --force --reason "merged: pull request 1301"
✓ Closed mu-346 — Change: world-edit: merged: pull request 1301
[exit 0]
```

```console
[owner]$ bd ready --plain --exclude-type epic
📋 Ready work (1 issues with no active blockers):

1. [P2] [change] mu-347: Change: world form in the terminal client
[exit 0]
```


## 8. The history of one item

```console
[owner]$ bd history mu-907 --limit 4
📜 History for mu-907 (4 entries)

3g033eng86d76vtma6grtn79b4pr320k 2027-01-02 09:55:30
  Author: beads
  ✓ mu-907: Change: the id of a block [P1 - closed]

r0bpjph20mpfn2b6p5b58034sajjqsrk 2027-01-02 09:55:29
  Author: root
  ✓ mu-907: Change: the id of a block [P1 - closed]

ui0hlimu3bfih7dp0c2kq3tlr4c1od6a 2027-01-02 09:55:29
  Author: beads
  ✓ mu-907: Change: the id of a block [P1 - closed]

6l4o4qq8ueltch7laspgm1ekim72gsgs 2027-01-02 09:55:28
  Author: beads
  ◇ mu-907: Change: the id of a block [P1 - in_review]
[exit 0]
```


## 9. The triage view

```console
[owner]$ uv run --script ./views.py triage
Not closed, no phase: 180
  task 104, change 21, epic 13, idea 12, bug 11, feature 9, chore 5, decision 3, spike 2
Follow-ups with no parent, all deferred: 54
Chosen with no priority: 0
Children whose phase is not the phase of the parent: 0
[exit 0]
```

```console
[owner]$ bd epic status --eligible-only
✓ mu-1210 Plan: Phase 2 changes, part 2
   Progress: 3/3 children closed (100%)
   Eligible for closure

✓ mu-192 Follow-ups: test-harness cleanup in the mu-cli tests
   Progress: 6/6 children closed (100%)
   Eligible for closure
[exit 0]
```


## 10. The audit, with five made-up trails

```console
[owner]$ uv run --script ./audit_beads.py --dir . --root <repo> --trails ./fixtures/trails.json
parent-all-children-closed mu-192 Follow-ups: test-harness cleanup in the mu-cli tests
trail-bead-not-in-work trail 102 mu-347 is open
trail-names-no-bead trail 103 first line 'Tidy the pages of the client.'
[exit 1]
```
