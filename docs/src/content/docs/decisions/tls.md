---
title: TLS
description: A TLS world trusts the roots of the system, or only the certificate that its pin names, with the crypto provider aws-lc-rs.
sidebar:
  order: 28
---

## Decision

A world with `enabled = true` in its table `tls` connects with TLS 1.2 or TLS 1.3, through `tokio-rustls`. The TCP connect and the handshake share the connect time of 10 seconds. If the host is a DNS name, the handshake sends it as the server name (SNI). If the host is an IP address, the handshake sends no server name.

### Trust

A world with no `tls.pin` trusts only the roots of the system, through `rustls-platform-verifier`. So macOS and Linux each use their own trust store.

A world with a `tls.pin` trusts only the certificate whose SHA-256 fingerprint is the pin. A pin is the SHA-256 hash of the whole certificate. The server refuses every other certificate, also a certificate that the roots trust.

The roots can reject the pinned certificate. Some causes do not stop the pin: an unknown issuer, a certificate that signs itself, a wrong key purpose, and the dates. A certificate that signs itself and says that it is an authority counts too. So does a certificate that no certificate with the name of its issuer signed. The roots give this signature error if the trust store holds a certificate with that name and another key. The package `ssl-cert` of Debian and Ubuntu writes such a certificate with the host name of the machine. A certificate that signs itself can have the same name. Like an unknown issuer, the error says that no trusted root stands behind the certificate. A game can add certificates to its chain, and one of them can cause the same signature error. So for this error, the server asks the roots again about the certificate of the game alone. The second answer decides, so an added certificate cannot hide a broken name constraint. On macOS, the platform gives most errors of the system as an error that rustls does not name, such as an untrusted root or an expired certificate. On macOS, each such error does not stop the pin, whatever its cause. On Linux, such an error stops the pin, unless it is a wrong key purpose. For a date error or such an error of the platform, the server asks the roots again at a time inside the dates of the certificate. So a revoked certificate that also expired is still refused, where the platform checks revocation. Each other error of the roots, such as a revocation, refuses the certificate, also with a pin.

- The name of the certificate must match the host, with a pin too. A DNS name or an IP address in the subject alternative names must match. If the certificate has no subject alternative name of that kind, its common name must match the host. An IP address matches in any text form of the same address. A DNS name matches with no regard to ASCII case or to one final dot. The server refuses a certificate that the name check cannot read, with the error of the parser.
- The check of the handshake signature never stops for a pin. rustls makes that check through `webpki`, which cannot read a certificate of X.509 version 1. So the server refuses such a certificate, also with its pin, and the refusal says so.

A pin also turns TLS on when no layer sets `tls.enabled`, and the server logs a warning. A pin with `tls.enabled = false` from a layer is an error of the configuration. A pin with plain TCP would send the password in clear text.

For a world with no pin, the roots can reject the certificate for one of the causes above, with a name that matches. The disconnect event then shows the cause in words and the fingerprint, with a request to compare it with the fingerprint of the owner. It also shows the line `pin = "<fingerprint>"` for the table `tls`. The server never writes the pin on its own. `mu world import` asks before it writes the pin of a new game.

A refused certificate ends the connect, and the world does not connect again by itself. A `host` that is not a valid server name for TLS ends the connect in the same way, because a reconnect gives the same answer. A Linux system with no root certificate gives no roots. The server then logs a warning at the start. Each TLS world refuses its connect with the reason, and it does not connect again by itself, because only the user can fix the system. The other worlds connect.

A game can close the TCP connection with no TLS `close_notify`. The server reads that as the end of the stream, as on plain TCP, so the world ends with a normal close. A cut at the close of TCP then has the same risk as on plain TCP, and no more. The last lines can be lost, and a cut line shows as a prompt.

### Crypto provider

Each part of the workspace that uses rustls uses the provider `aws-lc-rs`: the game connections, the telemetry export and the certificates of the tests. A test makes sure that the binary does not link `ring`. The feature `prefer-post-quantum` of rustls puts the hybrid post-quantum key exchange `X25519MLKEM768` first. If the game does not offer it, the handshake uses `X25519`.

The licenses of `aws-lc-sys` are ISC, Apache-2.0, MIT and BSD-3-Clause, which the list of `deny.toml` already allows. The build of `aws-lc-sys` needs a C compiler on Linux and on macOS, and no other tool.

## Reason

The roots of the system cover a game with a certificate from a public authority, and an authority that the owner installed. Many games run with a certificate that signs itself, or with one that expired. A pin that the owner writes lets the owner play such a game, and it notices a changed certificate. The fingerprint has the form of `openssl x509 -fingerprint -sha256`, so the owner can compare the two before writing the pin.

The pin lives in the configuration of the world, beside `host` and `port`. So `mu world show` shows it with the file that sets it, and the server keeps no state of its own for TLS. A pin on first use needs such state, and it trusts the first certificate with no question. A pin that the owner writes needs one step before the first connect, and the refusal gives that step. The pin that `mu world import` offers is the same step: it shows the fingerprint, and writes it only after a yes. With no answer, it writes no pin.

A pin trusts one certificate and nothing else, as a known-hosts line of SSH does. So a host on the network path cannot pass with a certificate from an authority that the roots trust. A table `tls` in place of a boolean leaves room for later fields.

The name check with a pin stops a certificate for another host from passing as the pin. The common name counts only with no subject alternative name of that kind, because many certificates of games carry only a common name.

No switch turns the verification off. A world with TLS on either proves the certificate through the roots or matches its pin.

`aws-lc-rs` offers the post-quantum key exchange, and the project prefers post-quantum cryptography. One provider for the whole workspace keeps one crypto library in the binary.

## Source

The OpenSpec change `tls` recorded it. The `world-tls` capability holds the requirements. The guide [The configuration](/guides/configuration/) describes the table `tls` and the pin.
