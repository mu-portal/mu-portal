# Phase 0: the Dolt server for beads

This brief is for the session that works on the homelab. It states what mu-portal needs from a Dolt server, and how to show that the server is good enough. It belongs to the exploration of issue #1253, and `REPORT.md` holds the reasons.

Phase 0 changes nothing in mu-portal. No `.beads/` directory comes to `main` in this phase.

## What phase 0 proves

Beads is the issue tracker that the exploration tested, and `bd` is its command. Beads keeps its data in a Dolt database. Dolt is a SQL database with the history of git, and `dolt sql-server` serves it over the MySQL protocol.

With a database in each checkout, two agents on two Macs can claim the same item before they sync. With one server for both Macs, the second claim fails at once. The test of the exploration showed this with a server on a loopback port. Phase 0 shows it with a real server on another host:

- A claim on one Mac is refused on the other Mac at once.
- A copy of the data restores on a clean machine.

## What the homelab provides

The cluster of the homelab already runs a Dolt server, from an earlier use of beads there. On 2027-01-02 its configuration had TLS with a certificate from cert-manager, a refusal of each connection with no TLS, and a user for beads with a password. So phase 0 can be a new database and a grant on that server, and not a new server. The homelab session decides that, because the server has a plan for its removal. The list below holds for both ways.

1. One `dolt sql-server` with one database for mu-portal. The test used Dolt 2.6.0 and `bd` 1.5.1. `bd` 1.5.1 refuses a Dolt server older than 2.6.0, and beads pins 2.6.0 as the version that it measured. The same test also passed with a Dolt 2.9.1 server, and `evidence/server-dolt-2.9.1.md` holds that run. The documentation of beads says to treat an upgrade of a Dolt server as one-way.
2. A port that both Macs reach through Tailscale, and that no machine outside the tailnet reaches. The owner chose Tailscale for the connection on 2027-01-02.
3. TLS on that port, in addition to Tailscale. The owner requires it, and the cluster has cert-manager for the certificate. Dolt reads the key and the certificate from `listener.tls_key` and `listener.tls_cert`. With `listener.require_secure_transport`, it refuses a connection that has no TLS. On each Mac, set `BEADS_DOLT_SERVER_TLS` to `1`, and beads connects with TLS.
4. A user of its own for beads with a password, and no use of `root`. The owner chose this login for now. Beads reads the user from `BEADS_DOLT_SERVER_USER`. It reads the password from `BEADS_DOLT_PASSWORD`, or from the section `[host:port]` of the file `~/.config/beads/credentials`.
5. Storage that a restart keeps.
6. A copy of the database in a store that is not the git remote of the code. In the test, `bd dolt push` wrote the copy to a Dolt remote with the name `origin`. The store can be a bucket, a directory on another disk or a private git repository.
7. A health check with a restart. With the server down, no command of beads works, not even a read.

An agent runs no sync with the server. The copy is a job with a schedule on a machine that reaches the server. In the test, `bd sync` with a store pulled from the store and pushed to it, and it did nothing else. With no store, `bd sync` offers to take the git remote of the code as the Dolt remote. Set `BD_NO_REMOTE_ADOPT=1` on each machine, so that no agent accepts that on the public repository.

## The login methods

A Dolt server has three login methods:

1. A user with a password. The accounts are MySQL users, made with `CREATE USER` and `GRANT`. The server makes a `root` user at its first start unless `--skip-root-user-initialization` is set.
2. A TLS client certificate. `listener.require_client_cert` asks each connection for one, and `listener.ca_cert` names the CA that checks it. One account can ask for one with `CREATE USER ... REQUIRE X509`.
3. A signed token (JWT), through the part `jwks` of the configuration. Dolt built it for its hosted product, and its documentation says to ask the makers before other use.

Beads 1.5.1 in its server mode can use only the first method. It has no option for a client certificate or a token. An experimental mode, `bd init --proxied-server`, has options for a client certificate. The exploration did not test that mode.

So phase 0 uses a user with a password, over Tailscale and with TLS.

Beads in its server mode has no option for a CA certificate. So the certificate comes from a CA that the Macs trust already, and it holds the name that beads connects to. The exploration did not test what beads does with a certificate that it does not trust, so the test below has a step for it.

## What stays out of the public repository

mu-portal is public. Beads keeps the file `.beads/metadata.json` in git, and that file holds the mode, the host, the port, the name of the database and the id of the project.

- The password never goes into a file in git.
- Beads 1.5.1 warns that the port in `metadata.json` is deprecated, and it names the file `.beads/dolt-server.port` as the first source of the port.
- The host and the port must not show a private address to the public. Beads can read them from `BEADS_DOLT_SERVER_HOST` and `BEADS_DOLT_SERVER_PORT` on each machine. The other way is a name in `metadata.json` that resolves only inside the tailnet, such as the short name of the machine. The test of the exploration covered neither way, so phase 0 tests the one that the owner chooses.
- A second checkout must be a clone of git that holds the tracked `metadata.json`. A checkout that runs `bd init` again gets another project id, and the server refuses each of its writes.

## The test

Run the test in a scratch repository of git, and not in a checkout of mu-portal. The rows come from `.data/beads.jsonl`, which `to_beads.py` writes.

1. On the first Mac, make the scratch repository and connect it to the server:

   ```bash
   bd init --prefix mu --non-interactive --no-adopt --skip-agents --skip-hooks \
     --role maintainer --quiet --server --external --server-host <host> --server-port <port>
   bd config set types.custom "change,idea"
   bd config set status.custom "in_review:wip"
   bd config set allowed_prefixes "gh"
   bd import <path>/beads.jsonl
   ```

2. Push the scratch repository to a private remote, and clone it on the second Mac.
3. On the first Mac, run `bd undefer gh-907` and `bd update gh-907 --claim`. On the second Mac, run the same claim. Expected: the second claim fails with `issue already claimed by`.
4. Start eight claims of one other item at the same time, four on each Mac. Expected: one claim wins.
5. Stop the server, and run `bd ready` on one Mac. Expected: an error that names the server. Start the server again. Expected: `bd ready` works.
6. Try one read with a wrong password, and one with TLS off. Expected: the server refuses both. Try to connect to the port from a machine outside the tailnet. Expected: no connection.
7. Connect to the server by a name that its certificate does not hold, such as its address. Write down whether beads refuses the connection. If it does not, beads does not check the certificate, and the owner must know that.
8. Restore the copy from the store on a clean machine. Expected: `bd count` gives the same number as on the server, and `bd show gh-907` shows the claim.

If each step gives the expected result, phase 0 is done.

## The way back

Stop the server, and delete the database and the store. Nothing else changed.

## Open points for the owner

- The way to keep the host private: the environment variables on each machine, or a name in `metadata.json` that resolves only inside the tailnet.
- The store of the copy, and how often the copy runs.
- A session in the cloud and a job of CI are not in the tailnet, so they cannot reach the server. Phase 1 decides what they read. Recommended: the export that the copy holds, and no live read.
