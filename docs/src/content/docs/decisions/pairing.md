---
title: Device pairing
description: A device must pair with the server before it can attach. Each device proves one post-quantum key on every way to the server.
sidebar:
  order: 4
---

## Decision

A client on another device must pair with the server before it can attach. The server can list its paired devices and can revoke one. A client on the same machine uses a local socket and needs no pairing.

The pairing and the first transport, iroh, are built. Direct TLS and the tailnet node are planned. The [target architecture](/architecture/target/) shows the parts, and the guide [Devices](/guides/devices/) shows how to use them.

Three things stay apart, so each one can change alone: the identity of a device, the pairing, and the way to reach the server.

### The identity is one key for each device

Each device makes one ML-DSA-65 key pair, and the private key never leaves the device. The device uses the same key for each server that it joins. ML-DSA is a signature standard that a quantum computer cannot break as far as anyone knows. The server has an ML-DSA-65 key pair too. For each paired device, the server stores the public key, the type of the key and a scope. The type of the key lets a later kind of key join.

No key needs special hardware. The server runs on Linux and on macOS, also in a container, so its key is a software key. A native app on an Apple device can keep its own key in the Secure Enclave, the key chip of the device. The server sees no difference.

### Each side keeps its keys in one private file

| Side | File | What it holds |
|---|---|---|
| The server | `<journal>.devices`, beside the journal | The key of the server, its iroh key, the host as a device and the paired devices |
| A device | `mu/pairing.db`, in the data directory of the person | The key of the device and the servers that it joined |

Both files are SQLite files with the mode 0600. `mu` refuses a file that the group or others can read, and it never replaces a file that it cannot read. The page [Stored data](/contributing/stored-data/) gives the format rules.

The first plan had a file for the key of the server alone. One file is safer, because nobody can lose the keys and keep the devices.

### A transport only carries bytes

`mu` runs its own TLS inside each transport, and both sides prove their keys in the handshake. So each way to the server asks for the same proof. The name or the key that a transport gives a peer is not the proof.

Each side shows its key as a raw public key (RFC 7250), with no certificate around it. The decision [ML-DSA handshake](/decisions/mldsa-handshake/) gives the measurements and the rules for this TLS.

The transports come in this order:

1. iroh, a library that connects two devices by their public keys through home routers. If no direct path exists, a relay carries the encrypted bytes. It is built, and the decision [iroh](/decisions/iroh/) gives the reason for its place.
2. Direct TLS to an address. It works on a local network, through a forwarded port and over any VPN, and it needs no third party. It is the next transport.
3. The tailnet node of the decision [Embedded Tailscale](/decisions/embedded-tailscale/).

### A scope limits a device

| Scope | What it allows | For |
|---|---|---|
| `read` | See the games | An agent |
| `play` | All of `read`, and send lines, connect worlds, reload the configuration and write layouts | A phone or a laptop, as the default |
| `owner` | Every call, except to pair a device | The main client of the owner |

Each call of the API needs one of the three scopes. The decision [API access](/decisions/api-access/) lists the calls. `play` can write a layout and reload the configuration, because a player changes the screen while playing.

### Only the host of the server pairs a device

The owner runs `mu pair` on the host of the server. The verb uses the Unix socket, and no other way can pair a device, whatever the scope of the caller is.

1. The verb shows a QR code and a link. Both hold the SHA-256 hash of the server key, the ways to reach the server and a one-time token.
2. The device reads the QR code or the link, connects, and compares the key of the server with the hash.
3. The device proves its own key, and sends the token and its name.
4. Both sides show the same code of six digits, and the owner confirms it on the host.
5. The server stores the device with its scope.

The token pairs one device, and it is valid for five minutes. A terminal client on a far machine has no camera, so `mu join` takes the link as text. It reads the link from standard input, so the link stays out of the history of the shell.

The code protects against a person who replaces the link and sits between the two sides. Such a person needs two connections, and two connections have two codes. No message holds the code. Each side computes it from the TLS connection and from one random number of each side. The server sends the hash of its number before it sees the number of the device, so nobody can try numbers until two codes are equal.

A device with the scope `owner` can revoke another device, because the server can run on a machine where the owner has no terminal at hand, such as a container. It cannot revoke itself, and nobody can revoke the host. If the owner revokes a device, the server closes the open connections of that device at once and deletes its settings. The server gives out no TLS session tickets, because a device with a ticket can connect again with no new check of its key.

## Reason

The server holds game passwords and the full history of play. A network address alone must not be enough to reach it. Revoking one device must not disturb the others.

Not every person has Tailscale or SSH, so neither one can be the proof. With one proof on each transport, a new transport adds a way to the server and no new rule about trust.

The project prefers post-quantum cryptography. The hybrid key exchange of the decision [TLS](/decisions/tls/) keeps a recorded connection secret, but it does not protect the identity of a device. An Ed25519 key is not post-quantum. `rustls` supports ML-DSA in the crypto provider `aws-lc-rs`, which the workspace already uses. A spike finished the handshake with an ML-DSA-65 key on each side, on Linux and on macOS, and ran the API over it.

An ML-DSA-65 public key has 1,952 bytes, which makes a dense QR code. The hash has 32 bytes, and it ties the link to the key of the server. The token is random and long. So the pairing needs no password protocol, which a short code as the only secret needs.

An API call can stop the server, change a secret, or read the whole journal as a backup. So a lost phone with the scope `play` does less harm than one with the scope `owner`. A stolen device can never add another device, because only the host pairs. With the scope `owner`, it can revoke the other devices, and the owner then pairs them again from the host.

The secret store is not the place for the key of the server. One of its stores is environment variables, and the server cannot write them for its next start. The server makes the key itself, so a file fits. The key is not the password of a game, and the rule that no password goes into a file stays.

## Alternatives

| Alternative | Why not |
|---|---|
| One Ed25519 key for each device, which iroh uses too | It is not post-quantum |
| The key of iroh as the identity | It is an Ed25519 key, and its makers plan a breaking change of the identity. The other transports then need a second proof |
| One key for each transport | Each device then has several keys, and a revocation must cover all of them |
| A key in the Secure Enclave or a TPM for every side | The server also runs on Linux and in a container, where no such chip is certain |
| The name of a tailnet peer as the proof | A person with no tailnet then has no proof |
| A passkey | It needs a domain name, and the server can be at an IP address |
| A paired device that pairs the next one | A stolen device can then add others |

## Cost

- Traffic over iroh or a tailnet is encrypted twice.
- To pair a device with a server in the cloud, the owner needs a shell on its host.
- Until direct TLS ships, a device on another machine needs iroh, also on the local network.
- If the file of the server with its keys is lost, each device must pair again.
- A person who can read the pairing file of a device can act as that device, until the owner revokes it. The file has no passphrase.

## Questions that are closed

- The terminal client keeps its key in one private file with the servers that it joined. `mu join` writes the file, so the pairing needs no other place for a key.
- iroh uses the public relays of its makers for now. The owner can name other relays or none. A relay of the owner can become the default later.

## Tested

- HTTP/2 runs over an iroh connection with the TLS of `mu` inside it. The tests of the workspace use real iroh endpoints on one machine, and the decision [iroh](/decisions/iroh/) tells what a person tried between two networks.
- A device that is not paired, a server with another key and a wrong signature are refused.
- A revoke ends the open connections of a device, also one with an open stream.

## Not tested

- A `rustls` handshake with a key in the Secure Enclave. It matters for a native app only.

## Source

The first exploration recorded the need to pair, in the OpenSpec change `project-foundation`. The owner decided the design on 2026-12-16, and put iroh before direct TLS on 2026-12-22. The OpenSpec change `device-pairing` built the pairing and iroh. On 2026-12-30, the owner decided that a device with the scope `owner` can revoke, and the OpenSpec change `change-device-id` built it.
