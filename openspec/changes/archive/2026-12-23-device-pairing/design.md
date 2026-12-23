# Design

## Context

The server binds one listener, `UnixSocket` in `crates/mu-server/src/listener.rs`, and `serve_on` gives each connection a `Caller` with a listener and a scope. Cedar checks each call before its handler. `mu-client` reaches a server through the trait `ApiTransport`, which has one implementation, `UnixTransport`. Each verb of `mu-cli` takes a `Server` with a socket path.

This change builds on the spike of the decision page ML-DSA handshake, in pull request #753. That pull request has no review thread. The spike showed the TLS: raw public keys, ML-DSA-65, X25519MLKEM768 and no session ticket, with `rustls` and `aws-lc-rs`.

Throwaway programs for this plan showed four more things, on one machine. That TLS and HTTP/2 run inside an iroh stream. Both sides get the same bytes from `export_keying_material`. The handshake of TLS 1.3 ends at the client first. So a client must read before it learns of a refusal. An I/O error from the stream type ends an open response stream of `axum`.

The names below use these libraries: `iroh` 1.7.0, `rustls` 0.23.49, `tokio-rustls` 0.26.6, `aws-lc-rs` 1.20.0, `qrcode` 0.15.0, `petname` 3.2.0, `rusqlite` 0.43.0 and `rusqlite_migration` 2.9.0.

## Goals / Non-Goals

**Goals:**

- A device reaches the server through two home routers, with one link and one yes.
- The proof of a device is one ML-DSA-65 key, and it does not depend on iroh. The next change can put the same TLS on a TCP socket.
- At the end of its command, a revoke is complete.
- A server that never pairs a device opens no new socket and contacts nobody.

**Non-Goals:**

- Direct TLS, a tailnet node, a phone app and the Swift binding.
- A relay of the owner. D11 only keeps the way open.
- A test of iroh, of its relays or of `rustls`. The tests cover the choices of this project.
- A claim of conformance to a standard. D14 lists the standards.

## Decisions

### D1: Two new crates

- `mu-identity` holds what both sides share: the keys, the TLS configurations, the messages, the link, the code, the start of an iroh endpoint and the open of a private SQLite file. It depends on no crate of the project except `mu-config`, for `DeviceName`.
- `mu-remote` holds the client side: the pairing file, `RemoteTransport` and the steps of `mu join`. It depends on `mu-identity`, `mu-client` and `mu-config`.
- `mu-server` depends on `mu-identity`, and `mu-cli` depends on both crates. `ALLOWED_EDGES` and `ALLOWED_CRATES` get these rows.

`mu-client` stays free of each network library. One crate for everything is no option, because it makes the server depend on `mu-client`.

`RemoteTransport` is the second shipped implementation of `ApiTransport`. It runs the contract of `crates/mu-client/src/transport/contract.rs`. This change adds no trait.

### D2: The keys and the TLS

`mu-identity/src/key.rs` makes a key with `PqdsaKeyPair::generate(&ML_DSA_65_SIGNING)` and stores its PKCS#8 form. The hash of a key is the SHA-256 of its public key in the form SubjectPublicKeyInfo. Each stored key has a kind, `ml-dsa-65`, so a later kind needs no new format.

`mu-identity/src/tls.rs` makes three configurations of TLS 1.3. Each one has X25519MLKEM768 as its only key exchange and ML-DSA-65 as its only signature. The server sends no ticket, and the client keeps no session.

| Configuration | Protocol name (ALPN) | Accepts |
|---|---|---|
| Server, API | `mu/1` | the key of a paired device |
| Server, pairing | `mu-pair/1` | any ML-DSA-65 key with a good signature |
| Client | one of the two | the server key with the known hash |

The server reads the first TLS message with `LazyConfigAcceptor`. If the message asks for `mu-pair/1` and a pairing is open, it takes the pairing configuration. Else it takes the API configuration, and `rustls` refuses the unknown protocol name.

The verifier of the server gives `AccessDenied` for a key that it does not know. This table holds the outcomes that the spike recorded. The tests of `mu-identity` expect the same ones:

| Case | Who refuses | Alert |
|---|---|---|
| A device that is not paired | server | `AccessDenied` |
| A server with another key | device | `AccessDenied` |
| A wrong signature | the side that checks it | `DecryptError` |
| A device with an Ed25519 key | server | `CertificateRequired` |

### D3: The file of the server

The functions `private_dir`, `checked_dir` and `current_uid` move from `crates/mu-cli/src/socket.rs` to `mu-identity/src/private_file.rs`, and `mu-cli` calls them there. So one copy of the rule for a private path exists.

`<journal>.devices` is a SQLite file. `mu-server/src/devices/store.rs` owns it, and `mu-identity/src/private_file.rs` opens it. The open makes a new file with the mode 0600, and it refuses a symbolic link, a file of another user and a mode with a bit for the group or for others. Before SQLite opens the file, it reads the header with `sqlite_header`. That function moves with its module from `mu-core` to `mu-config`, so that `mu-identity` can use it. An empty file counts as new, because a stop between the create and the first write leaves one. It holds no key. SQLite keeps its default rollback journal, so no second file with keys stays.

Format 1 has two tables:

- `server`: one row with the kind and the private key, the iroh key, the last UDP port, and the name that the user took from an offer, if there is one.
- `devices`: the hash of the key as the primary key, the kind, the public key, the unique name, the scope and the time of the pairing.

The server makes the file at the first pairing, under the lock of its journal. Migrations:

1. The migration: this is the first format, so no old data exists. A later format adds one entry to the list of `rusqlite_migration`.
2. The library: `rusqlite_migration`.
3. The copy: the first format needs none. A later migration makes the copy that the page Stored data asks for.
4. The test: `a_device_file_of_format_1_opens` reads a file that the first build wrote. The file is test data in `crates/mu-server/tests/data/`. It holds keys that only this test uses.

The decision page planned a separate key file. One file cannot lose the keys and keep the devices, so it is simpler. An unknown or damaged file is never replaced, because its keys cannot come back.

### D4: The pairing file of a device

`mu-remote/src/store.rs` owns `mu/pairing.db` with the same `private_file` open and the same four points for its format 1. `mu-cli` makes the path and passes it. One function gives the data directory, for the journal and for this file. It comes out of `default_journal` in `crates/mu-cli/src/journal.rs`. Its tables are:

- `device`: one row with the kind and the private key.
- `servers`: the hash of the server key as the primary key, the unique name, the iroh key, the relays, if they are the defaults of the server's build, and the addresses.

`mu join` writes the key of the device before it connects. It writes the server only after the server says that the device is stored. If the device stops between these two steps, the server knows a device that knows no server. A new pairing with the same key repairs it.

Two client processes can use the file at once. SQLite locks it, and each open waits up to 5 seconds for the lock.

### D5: iroh starts late and stops early

`mu-identity/src/endpoint.rs` starts an endpoint with `presets::Minimal`, so iroh publishes no address and reads no directory. The server gives it the stored iroh key, the relays of D11 and the last UDP port. If that port is taken, it takes another one and stores it. A client uses a new iroh key at each start.

`mu-server/src/devices.rs` holds the type `Devices`. It has the states `Off`, `Idle`, `On` and `Failed`. If a device is paired, `Devices` starts the endpoint with the server. Else the first open pairing starts it. With no device and no open pairing, `Devices` stops the endpoint.

A start that fails gives one warning. While a device is paired, `Devices` tries again with `backon`, from 1 second to at most 60 seconds. The function that binds is an argument, so a test can make the first try fail.

A device file that cannot be read gives one warning until it can be read again. `Devices` then looks at the file again with the same delays. It keeps an endpoint that runs, because the error says nothing about a device.

A stop waits at most 2 seconds for the open calls and the open handshakes together, and then at most 1 second for the last packets of iroh. So a device with no network does not hold up `mu server stop` past its default wait of 5 seconds. A stop also ends a call of `mu pair` that waits for a relay.

`Devices` also watches `home_relay_status` of the endpoint. The change from connected to not connected gives one warning, and only a new connection arms the next one. The watch takes a stream of states, so a test sends them.

### D6: One task for each connection

`mu-server/src/devices/listener.rs` implements the trait `Listener` of `axum`. An accept task takes each iroh connection and gives it a task of its own. The steps after the accept are one function over any stream that reads and writes, with a semaphore and the registry. The direct TLS listener can call the same function:

1. A semaphore with 32 permits bounds the handshakes. With no permit, the server closes the connection.
2. Within 10 seconds, the task accepts one stream and runs the TLS handshake. For a pairing, the token must also arrive in this time. A connection has one stream, and each open of the client makes a new connection.
3. For `mu/1`, the task registers the connection by D7 and sends `Hello`. For `mu-pair/1`, it runs D8.
4. The stream goes through a channel to `accept`, and `serve_on` serves it as it serves a Unix socket.

`Hello` holds the iroh key, the relays and the addresses of the server. It also tells the client that the server accepted it. A message is a length of 4 bytes and then JSON, with a limit of 16 KiB. The reader takes exactly these bytes, so HTTP/2 starts at the next byte. `LengthDelimitedCodec` of `tokio-util` can read past the message, so it does not fit here.

`Caller` gets the name of the device, and `ListenerKind` gets `Iroh`. `Caller` is then `Clone` and no longer `Copy`.

### D7: The registry and the revoke

`mu-server/src/devices/registry.rs` holds a `CancellationToken` for each open connection, by the hash of the device key. The registry and the store share one lock.

- Register: take the lock, read the device from the store, and add the token. If the store has no such device, the connection ends.
- Revoke: take the lock, delete the row, and cancel each token of the device. Close each iroh connection, which ends its bytes at once. Then wait for the end of the tasks, for at most 5 seconds. At that limit the revoke still succeeds, because no byte can pass, and it logs one warning.

So a connection is either in the registry before the delete, or it does not find its row. The stream type returns an I/O error after the cancel, and that ends the open streams. The server closes the iroh connection with the code `not-accepted`. So a client that runs learns the reason, also before a stop of iroh.

If the store cannot be read, the server does not know whether the device is paired. It closes the connection with the code `unsure`, and the client tries again. The log names the file.

A pairing with a known key uses the same steps: it replaces the row and ends the old connections. Its close code is `paired-again`. A client treats that code as a lost stream, so it connects again with the new scope.

### D8: The pairing

`mu-server/src/devices/pairing.rs` holds at most one open pairing in memory: the token, the scope, the end time and the state. The states are waiting, naming, asking and ended.

1. `OpenPairing` makes a token of 16 random bytes and starts iroh. It waits at most 10 seconds for the first relay, then sends the link.
2. The device connects with `mu-pair/1`, checks the hash of the server key, and sends its token and its name. The server compares the tokens with `verify_slices_are_equal` of `aws-lc-rs`. The device now holds the pairing, and the server refuses each other device.
3. The server checks the name. For a taken name it answers `name-in-use`, and `mu join` sends another name on the same connection. If the device goes away in this state, the pairing waits again and the link stays good.
4. Both sides exchange their numbers and compute the code. The server sends the question to `mu pair`, with a random id.
5. `AnswerPairing` brings the id and the yes or the no. The server ignores an answer with another id, so a late yes never stores another device. On a yes, the server stores the device and tells it. It then closes the connection.

The code is a number from 0 to 999999. Before it, both sides fix one random number each: the server sends the SHA-256 of its number, the device sends its number, and the server then sends its own. The device ends the pairing if that number does not have the hash. The code comes from 8 bytes of `export_keying_material` with the label `EXPORTER-mu-pairing-code` and both numbers as the context, modulo one million. `mu-identity/src/code.rs` holds the steps of both sides.

Somebody who replaced the link is between the two sides and needs two connections, and these have two codes. Without the hash, that person could repeat the own half of one handshake until the codes are equal, in about a million tries with no message to anyone. With the hash, each number is fixed before the other one is known. So one guess is right with a chance of one in a million, and the token allows one try.

`OpenPairing` is a stream. When `mu pair` ends, the stream ends, and a guard closes the pairing. The five minutes and the two minutes for the answer use the clock of `tokio`, so a test moves it. The five minutes also end the state naming.

After the end of the first pairing, a server with no device stops iroh. Then `mu join` gets no answer at all. So its text for a server that does not answer also says that the link can be too old or used, and that `mu pair` makes a new one.

### D9: The API

`DeviceService` in `crates/mu-proto/proto/mu/v1/portal.proto` has `OpenPairing`, `AnswerPairing`, `ListDevices` and `RevokeDevice`. The policy gets a rule for it: the scope `owner` and `principal.listener == "unix"`. The schema gets the attribute `listener`. A call of this service over another listener always gets the host sentence of the spec, with each scope. The check asks Cedar a second time with the listener `unix` and the scope `owner`. If that is allowed, and the same scope over the listener of the caller is not, the call is for the host.

`Access::allows` hides an error of Cedar today: `question(...).is_ok_and(...)` makes it a refusal by scope. It now returns three outcomes: allowed, refused and failed. An error in the diagnostics of the answer is also a failure. `GetServerStatusResponse` gets the state of iroh and two counts.

`AddWorld` stays in the scope `owner`, but the handler refuses a secret reference from a caller that is not on the Unix socket. The request also names the host of the game, and the server sends the secret to it at the login. So a stolen device could else read each secret that the server can read. The policy sees no field of a request, so the handler makes this check. A type or `global.toml` can hold a login too, and a new game gets it with no word in the request. So the store resolves the new game with no login in the character file, and it refuses the game of a device if that gives a login or an error. A typed password does not help, because a later add or rename could put a world with no login into the game. A character file with no game file is the same risk, so a device cannot make a game that has one, by an add or by a rename. A game that exists keeps its host, so the store lets a device add a world to it.

### D10: The client that is not accepted

`OpenError` gets a second kind, with a full sentence as its text. `RemoteTransport` gives it for the alert `AccessDenied`, for the close code `not-accepted` and for a server with another key.

`PortalClient` keeps the first such error in a `OnceLock` that its connector shares. The connector opens nothing after it. Each call returns `ClientError::NotAccepted` with the text. `Resume::open` and the watch of the configuration stop their loops, and the stream gives `ClientEvent::NotAccepted` one time. `mu-model` shows the text as a warning and keeps the lines on the screen. This repairs #754.

A server that does not answer is another case: the client tries again as before. The error of a verb then says that the server does not run or has no paired device.

### D11: The relays

`mu-identity/src/relays.rs` has one function for the default relays of the build. Today it returns `iroh::defaults::prod::default_relay_map`, so no host name of n0 is in this repository. A relay of the owner later replaces this one function.

The link of `mu pair` holds only a relay that is connected. If none is, it holds the addresses of the machine and the relays that `server.toml` names, so a device can use a relay that comes back later.

`[iroh]` in `server.toml` has `enabled` and `relays`. The type `ServerFile` in `crates/mu-cli/src/server_config.rs` reads it with its other tables.

The link holds the home relay. If no relay answers, or with `relays = []`, it holds up to eight addresses and the loopback address, for a device on the same machine.

The link and `Hello` say which of three cases the server has: the default relays, relays of `server.toml`, or none. A device dials the stored relays and addresses in one address, and iroh tries them all. Only in the first case it adds the default relays of its own build. In the third case it starts its endpoint with `RelayMode::Disabled`. So a server that turns the relays off keeps its devices away from them too.

### D12: Each verb finds its server

`Server` in `crates/mu-cli/src/bootstrap.rs` gets a place: a socket path or a joined server. `server_of` serves the client verbs, with the default of the spec. `host_server_of` serves the verbs of the host. It refuses a joined server and ignores the pairing file.

A new module `crates/mu-cli/src/joined.rs` opens the pairing file and makes the `PortalClient`. The checks of the socket directory and the start of a server move behind the place, so a joined server passes neither. New files hold the verbs: `pair_verb.rs`, `join_verb.rs` and `device_verb.rs`.

`mu world import` looks for files in the configuration directory of the server on the local disk today. For a joined server it makes no such check. It uses the list of the worlds, and an answer `already_exists` of the server counts as a world that is there.

`name_offer.rs` holds the question for a name, for `mu pair` and `mu join`. It says why the name does not fit and offers two words of `petname`. It takes Enter, `y`, or another name. `petname` gives lowercase words with a hyphen, and `DeviceName` checks each of them. The offer replaces only a host name. A bad value of `--device` or `MU_DEVICE` stays an error, because the user wrote it.

`mu pair` writes the link and the QR code to stdout, and the question to stderr. `qrcode` renders the code with half blocks. `mu join` reads one line from stdin. It takes no link as an argument, because other users can read the arguments of a process.

### D13: Telemetry

- The API span gets `mu.device`, and `mu.listener` gets the value `iroh`.
- `mu.pairing` is one span for each pairing, with its outcome. `mu.device.handshake` is one span for each handshake, with its outcome.
- The metrics are those of the spec. The client keeps its span `transport.open`, with `mu.transport` equal to `iroh`.
- One type in `crates/mu-server/src/warnings.rs` limits the warnings: the start of the window, the count of the lines and the count of the refusals with no line. The refused calls have one value of it, and the refused handshakes another. `governor` does not fit. Its quota gives a new place every 6 seconds, so more than 10 lines pass in a minute, and it does not count what it drops.
- The list `CRATES` of `crates/mu-cli/src/telemetry/pipeline.rs` gets `mu_identity` and `mu_remote`. Else their spans reach no export.
- The stderr layer drops each line of iroh and its network crates, because such a line can hold a key or an address. The export takes only the crates of the project already. A warning of `mu` about iroh names the kind of the error, not its text.
- `Debug` of a key, a token and a link writes no secret. The private types use `secrecy`.

### D14: The standards

The change claims no conformance. The table says what it uses, and what it does not claim:

| Standard | Used for | Not claimed |
|---|---|---|
| RFC 8446, TLS 1.3 | the handshake, by `rustls` | each clause |
| RFC 7250, raw public keys | the form of both keys | each clause, and the use with other software |
| The draft for ML-DSA in TLS 1.3 | the signature | each clause, and a later version of the draft |
| RFC 9001 and RFC 9000, QUIC | the transport, by iroh | each clause |
| ISO/IEC 18004, QR code | the code of `mu pair`, by `qrcode` | each clause |

The tests cover the choices of the project: which keys, which key exchange, no ticket, and who refuses what.

### D15: The spike

The design uses the spike as the page Spikes asks. Each item under "Not tested" of its page gets an answer:

| Item | Answer |
|---|---|
| Linux with no container, x86-64 with no emulation | CI runs the new tests on its Linux and macOS runners |
| A real network | Task 0.2, by a person. The owner accepted a Linux server at a hosting company as the second network, with a container behind address translation in place of a second home or mobile network |
| A second TLS library | Not a goal |
| The clauses of the standards | Not claimed, D14 |
| The text of a refused device | D10 |
| The first pairing | D8 |
| The close of open connections | D7 |
| A limit for handshakes | D6 |
| `rustls` 0.24 | Not a goal |
| The Secure Enclave | Not a goal |
| The TLS inside iroh | A throwaway program for this plan, and the tests of this change |

The recorded evidence that this change needs is the table of D2. It becomes the expected values of the tests, so no result file moves. The sizes and the times of the spike stay on its page.

The Source part of that page says that `run.sh` makes each result again. That is not right for the times, which differ at each run. The task of the page corrects it. The crate `spikes/mldsa-handshake` stays until the archive of the direct TLS change, which is the last one that cites the page.

### D16: Documentation

The tasks of group 7 name each page. The overview picture and the target views change too, because iroh now comes before direct TLS.

### Enforcement

| Rule | Enforced by |
|---|---|
| `mu-client` links no network library | `crates/mu-cli/tests/workspace_boundary.rs` |
| Only the listed crate edges exist | the same test |
| A call with no rule is refused | the policy and its schema test |
| Only the host pairs or removes a device | the policy, and `each_call_has_the_scope_of_the_spec` |
| A private file has the mode 0600 | `private_file.rs` and its tests |
| No key and no link in the telemetry | `a_pairing_leaves_no_secret_in_the_export` |
| The licenses of the new crates | `cargo deny` in CI |
| No page under `docs/` names an issue | review alone |
| Two real networks work | a person, in tasks 0.2 and 8.1 |

## Risks / Trade-offs

- iroh fails between real networks → Task 0.2 tests it before other work. If it fails, the work stops, and the owner decides again.
- The relays of n0 stop, or refuse an old build → `server.toml` names another relay, and direct TLS follows.
- The binary grows by about 7 MB, and the build gets about 65 more crates → The owner accepted it. The tests of the crates cost build time in CI.
- A person says yes without a look at the code → The question holds the name and the code, and only `y` or `yes` counts. The default is no.
- A stolen pairing file gives the access of the device → The file has the mode 0600, and the owner revokes the device. A passphrase is not in this change.
- iroh 1.x changes its API → One file in `mu-identity` starts the endpoint, and one file on each side uses it.
- Many strangers who know the iroh key fill the 32 handshakes → Only a holder of a link or a paired device knows that key. The connected devices go on.

## Migration Plan

1. The upgrade changes no stored data. A server with no paired device runs as before.
2. The new API service is an addition, so an old client and a new server can talk on the Unix socket.
3. To go back, stop the server and start the old build. It ignores `<journal>.devices` and `pairing.db`. The table `[iroh]` in `server.toml` must go first, because an old build refuses an unknown table.

## Requirement map

| Requirement | Decision |
|---|---|
| mu pair opens one pairing | D8, D9, D12 |
| The link and the QR code | D11, D12 |
| mu join reads the link from stdin | D12 |
| Both sides show the same code | D8 |
| The owner answers on the host | D8, D12 |
| A link pairs one device within five minutes | D8 |
| A pairing needs iroh and a journal file | D3, D5, D8 |
| The name of a paired device | D8, D12 |
| A device that pairs again | D7 |
| The name of the server in the link | D3, D12 |
| The offer of a name | D12 |
| The scope of a paired device | D8, D9 |
| The server keeps its keys and its devices in one private file | D3 |
| A device file that the server cannot use | D3 |
| A device keeps its key and its servers in one private file | D4 |
| The name of a joined server | D4, D12 |
| mu leave forgets a server | D4, D12 |
| mu device list shows the paired devices | D9, D12 |
| mu device revoke removes a device | D7, D9 |
| A revoke ends the connections of the device | D7 |
| Both sides prove their keys on each connection | D2 |
| A pairing connection reaches no call | D2, D6 |
| The server uses iroh only for a device or a pairing | D5 |
| The table [iroh] of server.toml | D11 |
| A device keeps up with its server | D4, D5, D6, D11 |
| A refused device names the repair | D7, D10 |
| Limits for handshakes | D6 |
| An error of iroh does not stop the server | D5 |
| A paired device has the scope of its pairing | D6, D7 |
| The calls that only the host can make | D9 |
| A secret reference comes only from the host | D9 |
| A new game of a device inherits no login | D9 |
| A check that fails is an error | D9 |
| A call with no rule is refused | D9 |
| A refusal names both scopes | D9 |
| A URL names a joined server | D12 |
| A joined server is the default | D12 |
| A joined server needs no socket | D12 |
| The server URL | D12 |
| A URL names a Unix socket | D12 |
| The connect_wait option | D12 |
| A device that the server does not accept stops its tries | D10 |
| An error names its kind | D10 |
| A lost stream names its cause | D10 |
| The configuration fetch tries again | D10 |
| The verbs of the host refuse a joined server | D12 |
| mu server status reports iroh | D5, D9 |
| The server verbs find the server by its URL | D12 |
| No key and no link in the telemetry | D13 |
| Metrics of the devices | D13 |
| The warnings of refusals have a limit | D13 |
| An API span names its listener and its scope | D13 |
| A call that the server refuses for its scope leaves a span and a warning | D13 |

## Reuse

- The crate `crates/mu-identity/Cargo.toml` (new) uses `iroh`, `rustls`, `tokio-rustls`, `aws-lc-rs`, `rusqlite` and `rusqlite_migration`.
- The crate `crates/mu-remote/Cargo.toml` (new) implements the trait of `crates/mu-client/src/transport.rs` and runs its contract in `crates/mu-client/src/transport/contract.rs`.
- `crates/mu-identity/src/private_file.rs` (new) takes the rule for a private path from `crates/mu-cli/src/socket.rs` and the read of the header from `crates/mu-core/src/sqlite.rs`. That module moves to `crates/mu-config/src/sqlite.rs` (new).
- The path of the pairing file uses the data directory of `crates/mu-cli/src/journal.rs`.
- The default relays come from `iroh::defaults::prod`, and the random names from `petname`.
- `crates/mu-server/src/devices/listener.rs` (new) is a second value for `serve_on` of `crates/mu-server/src/listener.rs`.
- The host rule goes into `crates/mu-server/src/access/policy.cedar` and `crates/mu-server/src/access/schema.cedarschema`.
- The served API of the tests is `crates/mu-server/src/test_api.rs`.
- `crates/mu-server/src/warnings.rs` (new) is the one limit for both kinds of warnings. D13 says why no library fits.
- The waits use `backon`, as `crates/mu-client/src/events.rs` does.
- The new verbs follow `crates/mu-cli/src/config_verb.rs`, and their tests use `crates/mu-cli/tests/support/mod.rs`.
- The link uses `base64` of the workspace, the hashes use `sha2` and `hex`, and the names use `DeviceName` of `crates/mu-config/src/names.rs`.

## Invariants

- I1: A key that is not in the store reaches no handler of the API. Enforced: `crates/mu-server/src/devices/listener.rs`. Test: `an_unpaired_device_reaches_no_call`.
- I2: After a revoke returns, no connection of the device is open. Enforced: `crates/mu-server/src/devices/registry.rs`. Test: `a_revoke_ends_an_open_stream`, `a_revoke_during_a_handshake` and `a_revoke_at_its_time_limit`.
- I3: The server stores no device without a yes on the Unix socket. Enforced: `crates/mu-server/src/devices/pairing.rs`. Test: `only_a_yes_stores_the_device` and `a_yes_needs_its_question`.
- I4: A token works one time. Enforced: `crates/mu-server/src/devices/pairing.rs`. Test: `a_used_token_is_refused`.
- I5: A pairing connection never becomes an API connection. Enforced: `crates/mu-server/src/devices/listener.rs`. Test: `a_call_over_a_pairing_connection` and `a_call_after_the_yes`.
- I6: The server never replaces a device file that it cannot read. Enforced: `crates/mu-identity/src/private_file.rs`. Test: `a_file_that_does_not_open_keeps_its_bytes`.
- I7: With no device and no pairing, no iroh endpoint exists. Enforced: `crates/mu-server/src/devices.rs`. Test: `iroh_runs_only_for_a_device_or_a_pairing`.
- I8: After the server did not accept the client, the client opens nothing. Enforced: `crates/mu-client/src/client.rs`. Test: `a_refused_open_is_the_last_one`.
- I9: No log line and no export holds a private key, an iroh key, a token, a link, a code or the address of a device. Enforced: `crates/mu-cli/src/telemetry/pipeline.rs`. Test: `a_pairing_leaves_no_secret_in_the_export`.
- I10: In one window of a minute, at most 10 warnings of one kind reach the log. Enforced: `crates/mu-server/src/warnings.rs`. Test: `many_refused_calls_write_eleven_warnings`.
- I11: A device whose server has no relay contacts no relay. Enforced: `crates/mu-identity/src/relays.rs`. Test: `a_server_with_no_relay_gives_an_address_with_none`.

## Not covered

- A call that a handler started before the revoke can finish, such as a line that is on its way to the game. The revoke ends connections, not work.
- After the revoke of the last device, iroh stops. If that device was not connected, it gets no refusal. Its text says that the server cannot be reached.
- Two running servers with copies of one data directory have one iroh key. A device reaches either one. The guide says that this is not supported.
- A copied pairing file is the same device for the server. One revoke ends both copies.
- A device that was away while the server changed all its relays can fail to find the server. This happens if the server names its own relays, or if the build of the device has none of the new defaults. The device pairs again.
- A device whose server has `relays = []` finds it only at a stored address. After a change of the address, the device pairs again.
- A lost `<journal>.devices` cannot come back from a journal backup. Each device pairs again.
- A network that blocks UDP and HTTPS to the relays has no way through.
- The time of a pairing uses the clock of the host. A wrong clock shows a wrong day in `mu device list`, and it changes no right.
- Two real networks and the public relays have no test in CI, because a test must not depend on the service of another party.
