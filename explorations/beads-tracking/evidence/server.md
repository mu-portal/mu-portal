# Other places for the data: a store of its own, and one Dolt server

`server_test.py` wrote this file. Each block is one command and what it printed.


## A1. The data goes to a store of its own

The Dolt remote has the name `origin` and a `file://` address. A real store has an address of another git repository, of DoltHub or of a bucket. The git remote of the code is another `origin`.

```console
[a1 owner]$ bd dolt remote add origin file://<work>/beads-store
Added remote "origin" → file://<work>/beads-store
[exit 0]
```

```console
[a1 owner]$ bd dolt push --no-adopt
Push complete.
[exit 0]
```

```console
[a1 owner]$ git ls-remote origin
1af1541a7624ba397677812d980777ea813fa0cd	HEAD
1af1541a7624ba397677812d980777ea813fa0cd	refs/heads/main
[exit 0]
```

```console
[a1 owner]$ git log --oneline -1
1af1541 (HEAD -> main, origin/main) bd: update sync.remote
[exit 0]
```

```text
size of the store: 1.2 MB
```


## A2. A second clone gets the data from the store

```console
[a2 owner]$ bd bootstrap --yes
Synced database from file://<work>/beads-store
[exit 0]
```

```console
[a2 owner]$ bd count --status all
596
[exit 0]
```

```console
[a2 agent-b]$ bd undefer mu-907
* Undeferred mu-907 (now open)
[exit 0]
```

```console
[a2 agent-b]$ bd update mu-907 --claim
✓ Updated issue: mu-907 — Change: the id of a block
[exit 0]
```

```console
[a2 agent-b]$ bd sync
sync: push
Sync complete.
[exit 0]
```

```console
[a1 owner]$ bd sync
sync: push
Sync complete.
[exit 0]
```

```text
a1 mu-907: assignee='agent-b', status='in_progress'
```

```console
[a1 owner]$ git ls-remote origin
1af1541a7624ba397677812d980777ea813fa0cd	HEAD
1af1541a7624ba397677812d980777ea813fa0cd	refs/heads/main
[exit 0]
```


## B1. One Dolt server holds the database

The test starts `dolt sql-server -H 127.0.0.1 -P 49363` with a data directory of its own. It has no password, because it listens only on the loopback address.

```console
[b1 owner]$ bd init --prefix mu --non-interactive --no-adopt --skip-agents --skip-hooks --role maintainer --quiet --server --external --server-host 127.0.0.1 --server-port 49363

[exit 0]
```

```console
[b1 owner]$ bd config set types.custom "change,idea"
  Remove dolt_server_port from .beads/metadata.json to silence this warning.
[exit 0]
```

```console
[b1 owner]$ bd config set status.custom "in_review:wip"
Set status.custom = in_review:wip
[exit 0]
```

```console
[b1 owner]$ bd import ../rows.jsonl
Imported 596 issues from ../rows.jsonl
[exit 0]
```

```text
the import took 1.5 s
```

```console
[b1 owner]$ git ls-files .beads
.beads/.gitignore
.beads/README.md
.beads/config.yaml
.beads/metadata.json
[exit 0]
```

```console
[b1 owner]$ bd context
Backend:
  type:         dolt
  mode:         server
  database:     mu
  server:       127.0.0.1:49363
  project id:   33c1532a-a6e4-4ee1-b873-fc013aef63db
[exit 0]
```


## B2. A second clone uses the same database

The file `.beads/metadata.json` is in git and names the server. So a clone needs no setup of beads.

```console
[b2 owner]$ bd count --status all
  Remove dolt_server_port from .beads/metadata.json to silence this warning.
[exit 0]
```


## B3. Two clones claim the same item, with no sync

The server refuses the second claim at once.

```console
[b1 owner]$ bd undefer mu-907 mu-449
* Undeferred mu-907 (now open)
* Undeferred mu-449 (now open)
[exit 0]
```

```console
[b1 agent-a]$ bd update mu-907 --claim
✓ Updated issue: mu-907 — Change: the id of a block
[exit 0]
```

```console
[b2 agent-b]$ bd update mu-907 --claim
Error updating mu-907: issue already claimed by agent-a
[exit 1]
```

```text
b2 mu-907: assignee='agent-a', status='in_progress'
```


## B4. Eight agents in two clones claim one item at the same time

```text
exit codes {1: 7, 0: 1}
b1 mu-449: assignee='agent-1', status='in_progress'
```


## B5. Sixteen processes in two clones write at the same time

```text
48 creates in 2.4 s, exit codes {0: 48}, 48 distinct ids, median 0.8 s, slowest 0.9 s
```

```console
[b2 owner]$ bd count --status all
644
[exit 0]
```


## B6. The server pushes a copy to a store

The copy is a backup, and a place that a job with no access to the server can read.

```console
[b1 owner]$ bd dolt remote add origin file://<work>/backup
Added remote "origin" → file://<work>/backup
[exit 0]
```

```console
[b1 owner]$ bd dolt push --no-adopt
Push complete.
[exit 0]
```


## B7. The server is down

No command of beads works, not even a read.

```console
[b2 agent-b]$ bd ready
Error: failed to open database: Dolt server unreachable at 127.0.0.1:49363: dial tcp 127.0.0.1:49363: connect: connection refused
dolt_server_port in <work>/b2/.beads/metadata.json declares the Dolt server at 127.0.0.1:49363 externally managed, so bd did not start one.
Start that server, or point bd at the right endpoint.
[exit 1]
```
