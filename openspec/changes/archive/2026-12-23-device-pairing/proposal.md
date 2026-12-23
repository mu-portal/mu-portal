# Proposal

## Why

GitHub issue #653 tracks this change, and the change also closes #754. Today a client on another device cannot attach to the server, because the server listens on a Unix socket only. This change lets a person pair a device with one link, and then play from it, with no open port, no VPN and no SSH.

## What Changes

- The server gets a key of its own and a store of paired devices. Both are in one private file beside the journal.
- `mu pair` runs on the host of the server. It shows a QR code and a link, and it asks the owner to compare a code before it stores the device.
- `mu join` runs on the other device. It reads the link, makes the key of the device and keeps the server in one private file.
- The server listens over iroh. iroh is a library that connects two devices by their keys, through home routers. If no direct path exists, a relay carries the encrypted bytes.
- Inside iroh, both sides prove their ML-DSA-65 keys with the TLS of `mu`. Only a paired device reaches the API, and it has the scope of its pairing.
- A paired device cannot add a world with a secret reference. It gives the password itself.
- `mu device list` shows the paired devices. `mu device revoke` removes one and ends its connections at once.
- The verbs that only call the API work on a joined server: `mu client`, `mu world`, `mu layout`, `mu config`, `mu secret` and `mu journal`.
- A device that the server does not accept says so, and it names the repair. It does not try again with no end.
- The warnings of refused calls get a limit, and an error of the policy engine gets a log line of its own.
- `mu leave` makes a device forget a server.
- `mu server status` shows if iroh runs, and how many devices are paired and connected.
- The API spans name the listener and the device. New metrics count the connected devices, the handshakes and the pairings. No key, link, token or code reaches the telemetry.
- If a name is in use, or the host name is no valid name, `mu pair` and `mu join` offer a random name of two words and ask.

## Capabilities

### New Capabilities

- `device-pairing`: how a device pairs with a server, how both sides prove their keys, what each side stores, and how the owner lists and removes a device.

### Modified Capabilities

- `api-access`: a paired device is a caller with the scope of its pairing. Four new calls work only on the Unix socket, and so does a secret reference in `AddWorld`. A check that fails is an error, not a refusal by scope.
- `client-bootstrap`: a server URL can name a joined server, and a joined server is the default of the client verbs.
- `client-connection`: a client that the server does not accept stops its tries, and its error is a kind of its own.
- `server-process`: the verbs about the host take only a server of this machine, and `mu server status` shows the state of iroh.
- `telemetry`: the API spans name the device. The warnings of refused calls have a limit. New counts show the devices, the handshakes and the pairings.

## Impact

- Two new crates. `mu-identity` holds the keys, the TLS configuration, the link and the code, for both sides. `mu-remote` holds the pairing file of a device and the iroh transport of the client.
- `crates/mu-proto`: the service `DeviceService` with four calls.
- `crates/mu-server`: the store of the devices, the iroh listener, the pairing and the registry of the open connections.
- `crates/mu-client`: an open of a transport can say that the server does not accept the device.
- `crates/mu-cli`: the verbs `pair`, `join`, `leave` and `device`, the table `[iroh]` of `server.toml`, and the choice of the server.
- Dependencies: `iroh`, `qrcode`, `petname` for the random names, and `aws-lc-rs` and `tokio-util` as direct dependencies. The tests also use `rqrr`, which reads a QR code. In a throwaway program, iroh added about 65 crates and about 7 MB to a stripped binary. `deny.toml` gets four license exceptions. Three of them are for crates that only a browser build uses.
- Documentation: the decision pages Device pairing, ML-DSA handshake, Telemetry and Where the server runs, a new decision page about iroh, the guides Server and Client, a new guide about devices, the glossary, the page Command names, the page Stored data, the target architecture and both LikeC4 models.
- The dictionary of the commands in code does not change, because it holds only the entries of `mu client`. The page Command names lists the new top-level verbs. The glossary gets "device", "scope", "pairing" and "relay".

## Choices the owner will notice

- iroh comes before direct TLS. The decision page planned the other order. The next change adds direct TLS on `127.0.0.1:6874`.
- The first `mu pair` starts iroh, and the server then connects to a public relay of n0, the company behind iroh. That relay sees addresses, iroh keys, times and amounts, and not the content. n0 gives no guarantee for it.
- With no paired device and no open pairing, the server contacts no relay.
- The table `[iroh]` of `server.toml` names other relays, or no relay, or turns iroh off. It applies at the next start of the server.
- A new build can have another default relay. A device tries the relays that its server told it last. If that server uses the default relays, the device also tries the default relays of its own build. A server that names its own relays, or none, keeps its devices away from the relays of n0.
- The link has about 170 characters. It works for one device and five minutes, and a restart of the server ends it.
- The code has six digits. Without a yes on the host, no device is stored.
- The scope of a device is `play`, unless `--scope` names another one. To change it, pair the device again.
- The name of a device is the device name of `mu join`. If it is in use, `mu join` says so and offers a random name, such as `brave-otter`. The link stays open during that question.
- The name of a server is the device name of its host. If the host name is no valid name, `mu pair` offers a random name, and the server keeps it.
- A name that a person took from an offer names the device at the server alone. The layer `clients/devices/` still uses the device name of the client.
- On a machine that joined one server, plain `mu` goes to that server and not to a local one. With two or more, `mu` names them and asks for `--server`.
- `mu server`, `mu doctor`, `mu migrate`, `mu pair` and `mu device` act on this machine only.
- A client waits 15 seconds for a joined server, and 5 seconds for a local one, unless `connect_wait` says another time.
- A server with a journal in memory cannot pair a device.
- A lost `<journal>.devices` means that each device must pair again. A backup of the journal does not hold it.
- Two running servers with copies of one data directory have one identity. This is not supported.
- The owner has two minutes to answer the question of `mu pair`.
- A revoked device that was not connected can get no answer at all, because the server stops iroh after the last revoke. Its text then says that the server cannot be reached.
- An error of iroh at the start is a warning. The server and its worlds go on.
- Untested in CI: two real networks and the public relays. A person tests them one time at the start of the work, and one time before the merge.

## Not in this change

- The direct TLS listener, `--listen`, `MU_LISTEN` and the port 6874. A new issue holds them, with the choices of the owner.
- A tailnet node.
- A phone app, the Swift binding, push notifications and a reader for the QR code. A terminal client pastes the link.
- A relay of the owner. The change only makes its later use possible.
- A change of the name or the scope of a paired device.
- Rules that depend on one device or one world.
- A new key for the server or for a device, with the pairings kept.
- A report of `<journal>.devices` and `pairing.db` in `mu doctor`. Both files have their first format, so no migration exists yet.
- A check of the socket directory inside `UnixSocket::bind`. `mu server` checks the directory before each bind already.
- The spans of #758, HTTP/2 keep-alive on the Unix socket (#43) and the direct writes of configuration (#173).

## Where this differs from the convention of the field

- An iroh program uses the key of iroh as the identity of a device. Here that key only finds the server, and a second handshake inside the stream proves the ML-DSA keys. The traffic is encrypted twice.
- An iroh program publishes its address in the directory of n0 by default. Here the server publishes nothing, and each device keeps the relays of its server.
- A tool such as magic-wormhole uses a short code as the secret. Here the secret is a long random token in the link, and the short code only shows that both screens are on the same connection.
- SSH keeps the private key, the known hosts and the authorized keys in text files. Here each side has one SQLite file with a format version.
- A remote client often reconnects with no end after a refusal. Here a refusal of the key ends the tries.
