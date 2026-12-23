---
title: iroh
description: A paired device reaches the server over iroh first, with the TLS of mu inside it. What a relay sees, and what a person tried on real networks.
sidebar:
  order: 5
---

## Decision

iroh is the first way for a device on another machine to reach the server. iroh is a library that connects two devices by their public keys, through home routers. If no direct path exists, a relay carries the encrypted bytes.

- `mu` runs its own TLS inside the iroh stream, by the decision [Device pairing](/decisions/pairing/). The key of iroh only finds the server.
- The server publishes no address, and it reads no directory. Each device keeps the relays and the addresses that its server gave it.
- The server contacts a relay only while a device is paired or a pairing is open. Otherwise it opens no network socket for iroh.
- The relays are the public ones of n0, the company behind iroh. The owner can name other relays, or none, or turn iroh off. With no relay, a device reaches the server only at an address of its machine.
- A device follows the choice of its server. It uses the default relays of its own build only if the server uses the default relays too.

## Reason

A pairing over iroh needs no open port, no VPN and no shell on another machine. Direct TLS needs an address that the device can reach, and most home routers give none.

The key of iroh is an Ed25519 key, which is not post-quantum. So it proves nothing to `mu`. Each side proves its ML-DSA-65 key in the TLS inside the stream.

A relay sees the network addresses of both sides, their iroh keys, the times and the amounts of data. It does not see the content.

## Alternatives

| Alternative | Why not |
|---|---|
| Direct TLS first | It needs a forwarded port or a VPN, so a person behind a home router cannot use it with no more work. It is the next transport, for a person who wants no third party |
| The key of iroh as the proof of a device | It is not post-quantum, and the other transports then need a second proof |
| The public directory of iroh, which finds a server by its key | It publishes the key and the addresses of the server. The link and the paired devices already hold them |

## Cost

- The bytes are encrypted two times: by the TLS of `mu`, and by iroh.
- iroh makes the binary larger and adds many crates to the build.
- A device that was away while the server changed its relays and its addresses can no longer find it. It must then pair again.

## Tried on real networks

On 2026-12-22, a throwaway program ran the endpoint, the public relays, the TLS of `mu` and HTTP/2 between two networks. One machine was a Mac behind a home router. The other was a Linux server at a hosting company. The link held only the relay, and no direct address.

| Server side | Client side | Path | Result |
|---|---|---|---|
| Mac, home router | Linux, public address | Relay, then direct in less than a second | Each request got an answer |
| Mac, home router | Linux, in a container behind address translation | Relay, then direct after 3 seconds | Each request got an answer |
| Mac, home router | Linux, in a container whose firewall drops UDP | Relay for the whole time | Each request got an answer |
| Linux, in a container behind address translation | Mac, home router | Relay, then direct after 3 seconds | Each request got an answer |

In each case the server side was killed and started again with the same iroh key. Each client then connected again with the same link. The client learned of the loss only from its own time limit of 10 seconds, because a killed process says no goodbye.

An endpoint found its relay in about 3 seconds in most starts. In one start it found none in 10 seconds, and iroh found one on its next try, 20 seconds later. For a relay that does not answer, iroh reports no state at all.

### The finished program

On 2026-12-23, a person paired a Linux server at a hosting company with a `mu` server on a Mac behind a home router. The `mu` server had its own data directory, socket and journal, and a fake world.

| Step | Result |
|---|---|
| `mu pair` on the Mac, `mu join` on Linux | Both sides showed the same six digits about one second after the link was pasted. After the yes, both sides reported the pairing |
| `mu` on Linux, and a line to the fake world | The client opened on the server of the Mac, and the answer of the world came back |
| A firewall rule dropped all packets that the client sent | The client showed that it lost the server after 34 seconds |
| The rule went away | The client was connected again within about a second, and the next line got its answer |
| `mu device revoke` on the Mac while the client ran | The client showed at once that the server does not accept the device |

Both machines were also in one Tailscale network, and iroh first chose the path through it. After the cut, a firewall rule kept the client out of Tailscale. iroh then used a direct path between the public IPv6 addresses. So `mu` does not need Tailscale, but iroh can use it if both machines have it.

## Not tested

- Two home networks, and a mobile network. The address translation of a mobile network can be stricter than the one of the container, and the relay then carries the bytes.
- A network that blocks UDP and also the HTTPS connection to the relays. It has no way through.

## Source

The OpenSpec change `device-pairing` records the choice of the owner and the plan.
