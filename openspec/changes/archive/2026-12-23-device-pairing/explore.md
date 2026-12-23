---
name: device-pairing
mode: full
status: adopted
recall: done
---
# Exploration: device-pairing

## Problem

Question: How does a person attach a client on another device to their server, with no SSH, no VPN and no open port, so that only a device that the owner accepted gets in?

Why: The server listens on a Unix socket only, so each client must run on the host (issue #653). The owner wants to attach from another device soon.

If nothing is done: A person needs a shell on the host to play from another device, and a phone app has no way in at all.

- K1: Each device and the server have one ML-DSA-65 key, as a software key. No key needs special hardware (owner, engram h5m3h25jkk).
- K2: `mu` runs its own TLS with that key inside each transport. The name or the key of a transport is no proof (owner).
- K3: The scopes are `read`, `play` and `owner`, and only the host of the server pairs or removes a device (owner).
- K4: Raw public keys, no session tickets, `rustls` with `aws-lc-rs`, X25519MLKEM768 (owner, decision page ML-DSA handshake).
- K5: Each stored format has a version from the start, and an existing library runs its migrations (engram emdksk4pxe).
- K6: `mu-client` names no transport library. A network transport is a crate of its own (spec client-connection).
- K7: Pairing presumes no SSH access and no Tailscale (owner, 2026-12-22).
- K8: The Swift binding, the native app and push notifications are not in this change (owner).

## Parts

- The keys, the TLS and the link, which both sides share.
- The store of the server: its keys and its paired devices.
- The iroh listener of the server, with the caller and the scope of a device.
- The pairing: `mu pair` on the host, `mu join` on the other device.
- The pairing file and the iroh transport of the client, and the choice of the server by each verb.
- The list and the revoke of a device.
- The text that a refused device sees.
- The telemetry and the limits for remote callers.

## Facts

| id | fact | source |
|---|---|---|
| F1 | The TLS of `mu` and HTTP/2 run inside an iroh stream. An unknown device gets the alert `AccessDenied`. | A throwaway program with iroh 1.7.0, both endpoints on 127.0.0.1, no relay |
| F2 | iroh with `tls-aws-lc-rs` and no default feature links no `ring`. It adds about 65 crates, about 7 MB to a stripped binary, and four crates that `deny.toml` does not allow. Three of the four are only for the browser. | `cargo tree`, `cargo deny check licenses`, the size of two release builds |
| F3 | A dial tries every relay URL and every IP address that the caller gives. | `iroh-1.7.0/src/socket/remote_map/remote_state.rs`, the comment at the send of the first packets |
| F4 | The free relays of n0 see addresses, keys, times and amounts, and not the content. n0 calls them suitable for development and hobby use, with no uptime guarantee. | https://docs.iroh.computer/iroh-services/relays/public |
| F5 | An I/O error from the stream type that a listener gives to `axum` ends the connection and its open response stream in less than 1 ms. | A throwaway program with axum 0.8.9 |
| F6 | Both sides of a TLS connection get the same bytes from `export_keying_material`. | The same program |
| F7 | A server that waits for the first bytes of HTTP/2 sends nothing first, so a client must get a byte from the server to learn that it is accepted. | The same program: the read waited for 2 s with no byte |
| F8 | A QR code of 107 characters takes 45 columns and 23 rows with half blocks. | A throwaway program with qrcode 0.15.0 |
| F9 | `mu-cli` checks the socket directory before each bind, through `private_socket`. | `crates/mu-cli/src/socket.rs`, `crates/mu-cli/src/server.rs` |
| F10 | Pull request 753 of the spike has no review thread. | `gh pr view 753` |

## Assumptions

| id | assumption | if false | status | evidence | memory |
|---|---|---|---|---|---|
| A1 | The TLS of `mu` works inside an iroh stream. | iroh cannot be the first way in. | tested | F1 | none: the design states it |
| A2 | Two devices behind two home routers connect through the relays of n0. | The change gives no way in with no setup. | accepted | The owner chose iroh after a question that said that the first task tries it between two real networks, before other work | none: a task of the change tests it |
| A3 | A device finds the server with its stored relays and the relays of its own build, with no address directory. | Each server must publish its address at a third party. | accepted | F3 shows the dial. The same first task tests it, with the directory off | none: a task of the change tests it |
| A4 | A later iroh keeps the kind of its key. | The server gets a new iroh key, and a device that was away cannot find it. | accepted | The pairing page names the plan of a change. The server tells each device its current iroh key at each connection | none: the design states it |
| A5 | Both screens can show a code that belongs to one connection. | The code check proves nothing. | tested | F6 | none: the design states it |
| A6 | A revoke can end an open stream at once. | A revoked device reads on. | tested | F5 | none: the design states it |

## Choices

| id | question | answer | decided | hard | notice | shown |
|---|---|---|---|---|---|---|
| C1 | Which way in comes first, and is this one change? | Two changes. This one has iroh, the keys, the store, `mu pair`, the far terminal client, the list and the revoke. The next one adds direct TLS. | operator | yes | yes | yes |
| C2 | Which relays does the server use? | The public relays of n0, only from the first `mu pair` on, and until no device is left. `server.toml` names other relays or turns iroh off. The default can later be a relay of the owner. | operator | no | yes | yes |
| C3 | What are the steps of a pairing? | A QR code and a link on the host, `mu join` on the other device, the same six digits on both, and a yes on the host. The link works for one device and five minutes. | operator | no | yes | yes |
| C4 | Where does the client keep its key and its servers? | One file with the mode 0600, `pairing.db`, which `mu join` writes. | operator | yes | yes | yes |
| C5 | Where does the server keep its key and its devices? | One file with the mode 0600 beside the journal, `<journal>.devices`. A server with a memory journal cannot pair. | agent | yes | yes | yes |
| C6 | Which scope does a device get? | `play`, or the scope of `--scope`. | operator | no | yes | yes |
| C7 | What does plain `mu` do on a machine that joined a server? | It uses the joined server. With two or more, it names them and asks for `--server`. | operator | no | yes | yes |
| C8 | Which verbs work from a far machine? | Each verb that only calls the API. The verbs about the host act on the host only. | operator | no | yes | yes |
| C9 | What are the names? | `mu pair`, `mu join`, `mu leave`, `mu device list`, `mu device revoke`, and `mu://<name>` for a joined server. | agent | no | yes | yes |
| C10 | What does a refused device see? | One sentence that names `mu pair`, and no endless retry. This repairs #754. | agent | no | yes | yes |
| C11 | What do the settings of direct TLS become? | The next change takes them. They are the address 127.0.0.1:6874, a flag, a variable and a table of `server.toml`. If the user set the address, a taken port fails the start. Else it gives a warning. | operator | no | yes | yes |
| C12 | Does the server publish its address in a directory of n0? | No. A device keeps the relays of its server. If the server uses the default relays, the device also tries those of its own build. | agent | no | no | yes |

## Options

| choice | option | depends on | source |
|---|---|---|---|
| C1 | iroh first, direct TLS next | A1, A2 | F1, F2 |
| C1 | Direct TLS first, iroh next | none | The decision page Device pairing |
| C1 | Both in one change | A1, A2 | The estimate of the size |
| C4 | One file for the key and the servers | none | The answer of the owner |
| C4 | A key file and the server in the URL | none | The first round of questions |
| C5 | One SQLite file for the keys and the devices | none | `crates/mu-server/src/images/store.rs` |
| C5 | A key file and a separate store | none | The decision page Device pairing |

## Stored names

| id | name | renamed | moved | copied | merged | made again |
|---|---|---|---|---|---|---|
| N1 | The name of a device, in the file of the server | not supported: revoke it and pair again | not supported: a name belongs to one server | not supported: two devices of one server never share a name | not supported: each device has its own key | A pairing with the same key replaces the row. For another key with a taken name, `mu join` offers a random name |
| N2 | The key of a device | not supported: a key has no name | The pairing file can move to another machine of the person, and it is then the same device | Two copies are one device for the server, and one revoke ends both | not supported: one file holds one key | A lost pairing file means a new key and a new pairing |
| N3 | The name of a server, in the pairing file | `mu leave`, and then `mu join --name` with a new link. The first name is the device name of the host | If `<journal>.devices` moves with the journal, the server keeps its keys | not supported: two running copies have one iroh key, and a device reaches either one | not supported: each server has its own key | A server with a new file has a new key, so each device pairs again |
| N4 | The path `<journal>.devices` | It follows the name of the journal. If only the journal gets a new name, the server starts with no device | Both files move together | See N3 | not supported: one journal has one file | See N3 |
| N5 | The relay URLs of a server, in the pairing file | The server sends its relays at each connection, and the device replaces the list | The same | none: a list is a value | none: a list is a value | For a server with the default relays, the device also tries those of its own build |

## Prior art

| id | problem | verdict | queries | sources | reason |
|---|---|---|---|---|---|
| P1 | Reach a machine behind a home router with no open port | adopt | iroh public relays rate limit discovery, and the Context7 docs of iroh | https://docs.iroh.computer/concepts/relays https://docs.iroh.computer/iroh-services/relays/public | iroh 1.7.0, MIT or Apache-2.0, released 2026-12-10. F1 shows that it fits |
| P2 | A QR code in a terminal | adopt | qrcode terminal unicode renderer | https://crates.io/crates/qrcode | `qrcode` 0.15.0, MIT or Apache-2.0. It renders half blocks. `qr2term` has a license that `deny.toml` does not allow |
| P3 | Pair two devices with a secret that a person carries | borrow | device linking QR code attack mitigation, and magic wormhole attacks | https://magic-wormhole.readthedocs.io/en/latest/attacks.html | Who learns the secret on the way can take the place of the device. So both screens show a code of the connection, and the owner compares it |
| P4 | TLS handshakes that do not wait for each other | build | tls-listener axum | https://crates.io/crates/tls-listener | `tls-listener` needs a listener of one stream type and gives no limit. iroh has an accept loop of its own, with one task for each connection |

## Walkthrough

1. On the host, the person runs `mu pair`. The server makes its keys, starts iroh, and the verb shows this:

   ```text
   Scan this code, or run mu join on the other device and paste the link.
   <the QR code>
   mu://pair/AbC...
   The link works for one device and five minutes. The device gets the scope play.
   ```

2. On the laptop, the person runs `mu join` and pastes the link at the question `Link:`. The laptop shows:

   ```text
   Connected to desk. The code is 402 917.
   Compare it with the code on the host, and answer there.
   ```

3. The host shows `laptop wants to pair. Does it show 402 917? [y/N]`. The person types `y`.
4. The host prints `laptop: paired with the scope play`, and the laptop prints `joined desk`.
5. On the laptop, `mu` opens the terminal client on the server `desk`.
6. On the host, `mu device list` shows `laptop`, its scope, the day of the pairing and its connection.
7. The laptop is lost. `mu device revoke laptop` prints `laptop: revoked`, and its connections end. The laptop shows that the server does not accept it and that `mu pair` on the host pairs it again.

## Risks

| id | risk | outcome | evidence |
|---|---|---|---|
| R1 | The relays of n0 fail, change or refuse an old build. | accepted | The owner chose them with the text of n0 in the question. `server.toml` names another relay, and direct TLS follows |
| R2 | A leaked link lets a stranger pair. | designed-out | C3: the code belongs to the connection, and only a yes on the host stores the device |
| R3 | A default relay changes while a device is away. | designed-out | C12: for a server with the default relays, the device also tries those of its own build |
| R4 | A revoke meets a handshake that is not finished. | designed-out | The listener registers a connection first, and then it reads the store again |
| R5 | iroh makes the binary bigger by about 7 MB and adds about 65 crates. | accepted | The owner saw both numbers and chose iroh |
| R6 | A person joins the server of a stranger and sends passwords to it. | designed-out | `mu join` shows the name of the server and never replaces a server that is there. With two servers, each verb asks for the name |

## Attack

| check | looked at | found |
|---|---|---|
| premise | C1 to C12, A1 to A6, N1 to N5 | O1 |
| old-data | N4, `crates/mu-core/src/journal/migrate.rs` | none |
| evidence | A1 to A6 and the three rounds of questions | O2 |
| cells | The columns hard and notice of C1 to C12 | none |
| undecided | The walkthrough, the parts, R1 to R6 | O3 |
| unasked | The parts against issue #653, #754 and the owner brief | none |
| prior-art | P1 to P4 and their sources | none |
| contradiction | K1 to K8 against C1 to C12 | O4 |

## Objections

| id | against | claim | answer | evidence | shown |
|---|---|---|---|---|---|
| O1 | C5 | A copy of the data directory on a second machine gives two servers with one iroh key. | fixed | N3 says that it is not supported, and a task puts the limit into the guide | yes |
| O2 | C1 | F1 used one machine, so it does not show a connection between two networks. | fixed | A2: the first task tests it. If it fails, the change stops there | yes |
| O3 | C7 | A joined machine needs a way back to its own server. | fixed | C9: `mu leave` removes a server from the pairing file, and `--server unix://` names the local one | yes |
| O4 | C1 | The brief said that iroh is not in this change. | refuted | The owner chose iroh first on 2026-12-22, after the question named the earlier order | yes |

## Not yet specified

None.
