---
title: ML-DSA handshake
description: rustls finishes a TLS 1.3 handshake with an ML-DSA-65 key on each side, on Linux and on macOS. Each side shows its key as a raw public key.
sidebar:
  order: 36
---

## Decision

Yes. `rustls` finishes a TLS 1.3 handshake in which the server and the device each prove an ML-DSA-65 key, on Linux and on macOS. The decision [Device pairing](/decisions/pairing/) keeps its key type.

Each side shows its key as a raw public key (RFC 7250), not as a certificate that signs itself.

These rules apply to the TLS of `mu` between a device and the server:

- Both sides allow only TLS 1.3, and only the signature scheme ML-DSA-65.
- Each side trusts the other by its public key alone. The verifier compares the key, and then `rustls` checks the signature of the handshake with that key. The project writes no cryptography for this.
- The hash of a key is the SHA-256 hash of its `SubjectPublicKeyInfo`. That is the standard encoding of a public key, and it also holds the type of the key. It is exactly what a raw public key puts on the wire.
- The server sends no session tickets (`send_tls13_tickets = 0`). A ticket lets a device resume an old session, and `rustls` does not ask the verifier again in a resumed session. So with tickets, a revoked device can connect again.
- A device does not take its own finished handshake as proof that the server accepted it. In TLS 1.3, the device finishes first, and the refusal of the server comes after that.

## Reason

The spike ran each check on three systems with `rustls` 0.23.49 and the crypto provider `aws-lc-rs` 1.20.0:

- macOS 27.2.1 on ARM64, an M4 Max
- Linux on ARM64, in a Debian container on the same machine
- Linux on x86-64, in the same container under emulation

Each check gave the same result on each system.

### The handshake

| Check | Raw public key | Certificate that signs itself |
|---|---|---|
| The handshake finishes with ML-DSA-65 on both sides | pass | pass |
| The server reads the public key of the device | pass | pass, after it parses the certificate |
| The device reads the public key of the server | pass | pass, after it parses the certificate |
| `GetServerStatus` and the first message of `Subscribe` run over HTTP/2 | pass | pass |
| The server knows the key of the device in each call | pass | pass |

The API check used the real parts of `mu`: the router of `mu-server` and the client of `mu-client`, over TCP. The TLS is one more implementation of the transport trait of `mu-client`, and neither crate changed. The server read the key of the device before it served the first call, so a layer in front of the API can find the device and its scope.

The key exchange was `X25519MLKEM768`, so the handshake is post-quantum in both of its parts.

### The refusals

Each of these handshakes failed in both forms, as it must:

| Case | Who refuses | What the other side reads |
|---|---|---|
| A device that is not paired | The server | `AccessDenied` |
| A server with another key | The device | `AccessDenied` |
| A client that shows the key of a paired device but signs with its own | The server | `DecryptError` |
| A server that shows the right key but signs with its own | The device | `DecryptError` |
| A device with an Ed25519 key | The server | `CertificateRequired` |

In each case in which the server refuses, the device had finished its own handshake before. So the open of the transport succeeded, and the first call then failed with "unavailable: h2 send failed: connection error". That text does not say that the server refused the key. The alert in the last column does say it, but the spike does not pass it on.

### A revoked device

A device connected once, the owner revoked it, and it connected again:

| Session tickets | The second connection |
|---|---|
| 2, the default of `rustls` | The server accepted the revoked device. The session was resumed, and the verifier did not run |
| 0 | The server refused the device |

In the resumed session, the server could still read the key of the device. So a second check after each handshake can also stop a revoked device. No tickets is the simpler rule, because one place then makes the decision. The cost is a full handshake for each connection, and that takes less than a millisecond of CPU time.

### The size and the time

The sizes are the same on each system. The time is the CPU time of both sides together, without a network. It is the median of 1000 handshakes. Ed25519 is in the table only to show the cost of ML-DSA.

| Key | Form | What a side shows | Sent by the device | Sent by the server | macOS | Linux, ARM64 |
|---|---|---|---|---|---|---|
| ML-DSA-65 | Raw public key | 1,974 bytes | 6,897 bytes | 6,643 bytes | 0.29 ms | 0.28 ms |
| ML-DSA-65 | Certificate | 5,453 bytes | 10,364 bytes | 10,112 bytes | 0.30 ms | 0.29 ms |
| Ed25519 | Raw public key | 44 bytes | 1,722 bytes | 1,468 bytes | 0.16 ms | 0.18 ms |
| Ed25519 | Certificate | 263 bytes | 1,929 bytes | 1,677 bytes | 0.16 ms | 0.18 ms |

Every handshake took three flights: one from the device, one from the server, and one more from the device. So ML-DSA adds no round trip. The private key takes 54 bytes in a file, because the file holds the seed of the key in the PKCS#8 format.

### Why a raw public key

- The certificate adds nothing that `mu` uses. Its name and its dates have no meaning here, and its signature on itself proves no more than the handshake does.
- It adds about 3.5 KB in each direction, mostly for that signature.
- `mu` must make the certificate with `rcgen`, which only the tests use today. A raw public key needs no such crate in the binary.
- The server must parse a certificate from a device that it does not know yet. A raw public key has a much smaller format.

The certificate has one advantage: more tools and libraries can read it. The two ends of this connection are both `mu`, so that does not count here.

### The crates and the licenses

| Crate | Features | License | In `mu` today |
|---|---|---|---|
| `rustls` | `aws_lc_rs`, `std`, `prefer-post-quantum` | Apache-2.0, ISC or MIT | yes, with these features |
| `tokio-rustls` | `aws_lc_rs` | MIT or Apache-2.0 | yes, with this feature |
| `aws-lc-rs` | `aws-lc-sys` | ISC, and Apache-2.0 or ISC | yes, through `rustls` |
| `rcgen`, for the certificate only | `aws_lc_rs` | MIT or Apache-2.0 | in the tests only |

No feature with the name "unstable" is necessary. The main workspace already locks each crate of the spike, at the same version. `mu` must name `aws-lc-rs` as a direct dependency, because `rustls` reads a key but does not make one. `cargo deny check licenses` passes with the `deny.toml` of the project and no new entry.

The document that adds ML-DSA to TLS 1.3 is an IETF draft, `draft-ietf-tls-mldsa`. Revision 06 waits for its publication as an RFC. `rustls` uses the number of that draft for ML-DSA-65, which is 0x0905.

## Not tested

- A Linux machine with no container, and an x86-64 machine with no emulation.
- A real network, with its delay, lost packets and a small packet size.
- A second TLS library on one side. Both sides were `rustls`, so the spike does not show that other software reads the same handshake.
- The clauses of RFC 7250 and of the ML-DSA draft one by one. The spike claims no conformance.
- The text that a device shows when the server refuses its key. The alert `AccessDenied` tells an unpaired device apart from other errors, but `mu-client` does not pass it on today.
- The first pairing, in which the server accepts a key that it does not know yet, together with a token.
- The close of the open connections of a device when the owner revokes it.
- A limit on the time and on the number of handshakes from devices that are not paired.
- `rustls` 0.24, which moves the crypto provider into a crate of its own. It had no release at the time of the spike.
- A key in the Secure Enclave, and the same TLS inside iroh.

## Source

The spike of issue 652, in pull request 753. The code is `spikes/mldsa-handshake`: `src/lib.rs` holds the TLS configuration and the verifier, and `src/api.rs` holds the server and the transport. The results are in `spikes/mldsa-handshake/results`, with one file for each system. The script `spikes/mldsa-handshake/run.sh` makes each result again. Run it on the code as merged in pull request 753, because the spike does not run on newer code:

- `run.sh here` runs every check on this machine. The exit status is 1 if a result differs from this page.
- `run.sh linux` runs the same checks in a Linux container, from the Dockerfile of the spike. `run.sh linux linux/amd64` does it for x86-64.
- `run.sh crates` lists the crates, their features and their licenses, and runs `cargo deny`.
