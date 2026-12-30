# Proposal

## Why

A world with a pinned certificate that signs itself cannot connect on a machine whose trust store holds a root with the same name and another key. The roots then report a bad signature and not an unknown issuer, and a pin does not stand in for a bad signature. Debian and Ubuntu make such a root, `/etc/ssl/certs/ssl-cert-snakeoil.pem`, with the host name of the machine as its common name. The Linux Rust job of CI fails for this cause on a runner whose image holds one for `localhost`. Issue #1153 tracks the change.

## What Changes

- A rejection by the roots becomes a fallback cause if a trusted root has the name of the certificate and another key. This holds for a root key of another kind, such as RSA against ECDSA, and for a root key of the same kind.
- A world with the pin of such a certificate connects.
- A world with no pin gets the refusal of a fallback cause. Its text names the cause as `no certificate with the name of its issuer signed it`, and it shows the line `pin = "<fingerprint>"`. Before the change, the text was `the certificate is refused: invalid peer certificate: UnsupportedSignatureAlgorithmForPublicKeyContext { … }` for a key of another kind, and `the signature of the certificate is bad` for a key of the same kind.
- `mu world import` asks about the pin of such a certificate, as for each other fallback cause. Before the change, it said that the world cannot connect.
- If the roots give this signature error for the chain of a game, the server asks the roots again about the certificate of the game alone. So a certificate that the game adds to its chain cannot turn a refusal, such as a broken name constraint, into a fallback cause.
- The decision page on TLS and the configuration guide name the new cause.

Not in the change:

- The trust store of the runner and the test `common_name_only` stay as they are.
- A pin still accepts only the certificate with its fingerprint.
- A revoked certificate, a broken name constraint, a wrong name and a certificate of X.509 version 1 still refuse a pinned certificate.
- A certificate with a signature algorithm that the server does not know is still refused, also with its pin.
- The check of the signature of the handshake does not change. A game that does not sign with the key of its certificate is still refused.
- The change adds no configuration key.

Where the change differs from the convention of the field: a browser shows one warning for each certificate that the roots reject, and the user can pass it. `mu` passes only the causes of its list, and only for the pinned certificate. The change adds one cause to the list.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `world-tls`: the list of the fallback causes gets a trusted root with the name of the certificate and another key. Two new requirements state what a world with a pin and a world with no pin get for it, and that a certificate that the game adds does not hide another cause.

## Impact

- `crates/mu-core/src/tls.rs`: the check for a fallback cause and the words of the cause.
- `crates/mu-fake-server/src/certificates.rs`: a test certificate with an RSA key.
- `crates/mu-core/tests/tls.rs`: the tests of the new scenarios.
- `docs/src/content/docs/decisions/tls.md` and `docs/src/content/docs/guides/configuration.md`.
- A change note of the kind Fixed.
- No new dependency, no change of the API and no change of stored data.
