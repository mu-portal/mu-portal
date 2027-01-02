# How beads syncs: two clones and a linked worktree

`sync_test.py` wrote this file. Each block is one command and what it printed.


## 1. The data goes to the git remote as a ref, not as files

```console
[mac1 owner]$ bd dolt push --yes
Configured Dolt remote origin from git origin.
Pushing to Dolt remote...
Push complete.
Adopting Dolt remote origin from git origin: <work>/origin.git
Committing .beads/config.yaml (sync.remote) under your git identity.
[exit 0]
```

```console
[mac1 owner]$ git ls-remote origin
cf362df7c6f39b8dfa7503c00240a3ef45644ea8	HEAD
53147bbd41b101876a8541482963504ecf248186	refs/dolt/data
c635db904eed61ecc22840d155dccbdd797a0540	refs/heads/__dolt_remote_info__
cf362df7c6f39b8dfa7503c00240a3ef45644ea8	refs/heads/main
[exit 0]
```

```console
[mac1 owner]$ git ls-tree -r --name-only HEAD .beads
.beads/.gitignore
.beads/README.md
.beads/config.yaml
.beads/metadata.json
[exit 0]
```

```console
[mac1 owner]$ git log --oneline -3
e98d56b (HEAD -> main) bd: update sync.remote
cf362df (origin/main) bd init: initialize beads issue tracking
14ac691 start
[exit 0]
```


## 2. A second machine gets the data from the remote

```console
[mac2 owner]$ bd bootstrap --yes
  Database: mu
Retrieving remote information.
Synced database from <work>/origin.git
[exit 0]
```

```console
[mac2 owner]$ bd count
596
[exit 0]
```


## 3. A linked worktree uses the database of its main checkout

```console
[mac1-wt agent-a]$ bd where
  database: <work>/mac1/.beads/embeddeddolt
[exit 0]
```


## 4. Sixteen processes write at the same time on one machine

Half of them run in the linked worktree. The database is in embedded mode.

```text
48 creates in 17.3 s, exit codes {0: 48}, 48 distinct ids, median 2.4 s, slowest 13.1 s
```


## 5. Eight agents claim one item at the same time on one machine

```console
[mac1 owner]$ bd undefer mu-645
* Undeferred mu-645 (now open)
[exit 0]
```

```text
exit codes {1: 7, 0: 1}
mac1 mu-645: assignee='agent-1', status='in_progress'
```

```console
[mac1 owner]$ bd sync
sync: pull (attempt 1/3)
sync: recompute-blocked
sync: push
Sync complete.
[exit 0]
```

```console
[mac2 owner]$ bd sync
sync: pull (attempt 1/3)
sync: recompute-blocked
sync: push
Sync complete.
[exit 0]
```


## 6. Two machines change other fields of one item

Both changes stay.

```console
[mac1 agent-a]$ bd priority mu-378 0
✓ Set priority of mu-378 — Client: keep the unsent draft of each world, and sync it to the other clients when idle to P0
[exit 0]
```

```console
[mac2 agent-b]$ bd update mu-378 --notes "a note from mac2"
✓ Updated issue: mu-378 — Client: keep the unsent draft of each world, and sync it to the other clients when idle
[exit 0]
```


## 7. Two machines change the same field of one item

The later change wins. The sync prints a notice on the machine that syncs second.

```console
[mac1 agent-a]$ bd update mu-346 --title "title from mac1"
✓ Updated issue: mu-346 — title from mac1
[exit 0]
```

```console
[mac2 agent-b]$ bd update mu-346 --title "title from mac2"
✓ Updated issue: mu-346 — title from mac2
[exit 0]
```


## 8. Two machines claim the same item before they sync

```console
[mac1 owner]$ bd undefer mu-449
* Undeferred mu-449 (now open)
[exit 0]
```

```console
[mac2 owner]$ bd undefer mu-449
* Undeferred mu-449 (now open)
[exit 0]
```

```console
[mac1 agent-a]$ bd update mu-449 --claim
✓ Updated issue: mu-449 — Change: the world tabs of a surface: keep, drop and order
[exit 0]
```

```console
[mac2 agent-b]$ bd update mu-449 --claim
✓ Updated issue: mu-449 — Change: the world tabs of a surface: keep, drop and order
[exit 0]
```

```console
[mac1 agent-a]$ bd sync
sync: pull (attempt 1/3)
sync: recompute-blocked
sync: push
Sync complete.
[exit 0]
```

```console
[mac2 agent-b]$ bd sync
sync: recompute-blocked
sync: push
Sync complete.
Notice: auto-merged issue mu-346; title, updated_at settled last-write-wins (the older side's edit was superseded)
Notice: auto-merged issue mu-378; updated_at settled last-write-wins (the older side's edit was superseded)
Notice: auto-merged issue mu-449; assignee, updated_at, started_at settled last-write-wins (the older side's edit was superseded)
[exit 0]
```

```text
mac1 mu-449: assignee='agent-a', status='in_progress'
mac2 mu-449: assignee='agent-b', status='in_progress'
```

The first machine syncs again. It gets no notice that it lost the claim.

```console
[mac1 agent-a]$ bd sync
sync: pull (attempt 1/3)
sync: recompute-blocked
sync: push
Sync complete.
[exit 0]
```

```text
mac1 mu-449: assignee='agent-b', status='in_progress'
mac1 mu-378: priority=0, notes='a note from mac2'
mac2 mu-378: priority=0, notes='a note from mac2'
mac1 mu-346: title='title from mac2'
```

The agent that lost the claim finds out only from a command that checks the holder.

```console
[mac1 agent-a]$ bd heartbeat mu-449
Error: heartbeat mu-449: issue already claimed by agent-b
[exit 1]
```

```console
[mac1 agent-a]$ bd update mu-449 --status in_review --if-assignee agent-a
Error updating mu-449: assignee mismatch: mu-449 is held by "agent-b", expected "agent-a"
[exit 13]
```

```console
[mac1 agent-a]$ bd update mu-449 --status in_review
✓ Updated issue: mu-449 — Change: the world tabs of a surface: keep, drop and order
[exit 0]
```


## 9. A sync before and after the claim closes the gap

The second machine syncs first, so it sees the claim and is refused.

```console
[mac1 owner]$ bd undefer mu-907
* Undeferred mu-907 (now open)
[exit 0]
```

```console
[mac1 agent-a]$ bd sync
sync: push
Sync complete.
[exit 0]
```

```console
[mac1 agent-a]$ bd update mu-907 --claim
✓ Updated issue: mu-907 — Change: the id of a block
[exit 0]
```

```console
[mac1 agent-a]$ bd sync
sync: push
Sync complete.
[exit 0]
```

```console
[mac2 agent-b]$ bd sync
sync: push
Sync complete.
[exit 0]
```

```console
[mac2 agent-b]$ bd update mu-907 --claim
Error updating mu-907: issue already claimed by agent-a
[exit 1]
```


## 10. What a commit message closes

`bd orphans` lists a bead that a commit names and that is still open or in progress.

```console
[mac1-wt owner]$ git log --format=%s%n%b -2
fix: the world tabs
Closes: mu-645
feat: the id of a block (mu-907)
[exit 0]
```

```console
[mac1-wt owner]$ bd orphans
⚠ Found 1 orphaned issue(s):
1. mu-907: Change: the id of a block
   Status: in_progress
[exit 0]
```

With the custom status `in_review`, the same bead is no longer listed.

```console
[mac1-wt agent-a]$ bd update mu-907 --status in_review
✓ Updated issue: mu-907 — Change: the id of a block
[exit 0]
```

```console
[mac1-wt owner]$ bd orphans
✓ No orphaned issues found
[exit 0]
```

```text
mac1 mu-907: status='in_review'  (the status did not follow the branch: each worktree and `main` see it)
```


## 11. The step that closes a bead after a merge

`close_merged.py` reads the trailer `Closes: mu-<id>` of each commit in a range.

```console
[mac1-wt owner]$ uv run --script ../close_merged.py main..lane-x
would close mu-645 (is in_progress) for 9b8cbd6 fix: the world tabs
[exit 0]
```

```console
[mac1-wt owner]$ uv run --script ../close_merged.py main..lane-x --apply
closed mu-645 (was in_progress) for 9b8cbd6 fix: the world tabs
[exit 0]
```

```text
mac1 mu-645: status='closed', close_reason='merged: 9b8cbd6 fix: the world tabs'
```
