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
1a4c4a870c879ca2f4c2c26a933494a7cc3fbb64	HEAD
1a4c4a870c879ca2f4c2c26a933494a7cc3fbb64	refs/heads/main
[exit 0]
```

```console
[a1 owner]$ git log --oneline -1
1a4c4a8 (HEAD -> main, origin/main) bd: update sync.remote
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
[a2 agent-b]$ bd undefer gh-907
* Undeferred gh-907 (now open)
[exit 0]
```

```console
[a2 agent-b]$ bd update gh-907 --claim
✓ Updated issue: gh-907 — Change: the id of a block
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
a1 gh-907: assignee='agent-b', status='in_progress'
```

```console
[a1 owner]$ git ls-remote origin
1a4c4a870c879ca2f4c2c26a933494a7cc3fbb64	HEAD
1a4c4a870c879ca2f4c2c26a933494a7cc3fbb64	refs/heads/main
[exit 0]
```


## B1. One Dolt server holds the database

The test starts `dolt sql-server -H 127.0.0.1 -P 59804` with a data directory of its own. It has no password, because it listens only on the loopback address.

```console
[b1 owner]$ bd init --prefix mu --non-interactive --no-adopt --skip-agents --skip-hooks --role maintainer --quiet --server --external --server-host 127.0.0.1 --server-port 59804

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
[b1 owner]$ bd config set allowed_prefixes "gh"
Run 'bd config --help' for valid namespaces.
[exit 0]
```

```console
[b1 owner]$ bd import ../rows.jsonl
Imported 596 issues from ../rows.jsonl
[exit 0]
```

```text
the import took 1.6 s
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
  server:       127.0.0.1:59804
  project id:   8e8714f8-48ce-4bc0-ac38-af1a6164d927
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
[b1 owner]$ bd undefer gh-907 gh-449
* Undeferred gh-907 (now open)
* Undeferred gh-449 (now open)
[exit 0]
```

```console
[b1 agent-a]$ bd update gh-907 --claim
✓ Updated issue: gh-907 — Change: the id of a block
[exit 0]
```

```console
[b2 agent-b]$ bd update gh-907 --claim
Error updating gh-907: issue already claimed by agent-a
[exit 1]
```

```text
b2 gh-907: assignee='agent-a', status='in_progress'
```


## B4. Eight agents in two clones claim one item at the same time

```text
exit codes {0: 1, 1: 7}
b1 gh-449: assignee='agent-0', status='in_progress'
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
Error: failed to open database: Dolt server unreachable at 127.0.0.1:59804: dial tcp 127.0.0.1:59804: connect: connection refused
dolt_server_port in <work>/b2/.beads/metadata.json declares the Dolt server at 127.0.0.1:59804 externally managed, so bd did not start one.
Start that server, or point bd at the right endpoint.
[exit 1]
```
