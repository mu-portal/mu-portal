# Design

## Context

See proposal.md for the reason.

The verifier of a handshake asks the roots first. If the roots reject the certificate, the function `is_fallback_cause` in `crates/mu-core/src/tls.rs` decides between two paths. For a fallback cause, the verifier checks the name, and then the pin or the refusal with the pin line. Each other error refuses the certificate.

On Linux, the roots are the `webpki` verifier of rustls with each certificate of the trust store of the system as a trust anchor. A file in `/etc/ssl/certs` becomes an anchor also if it is no authority. `webpki` builds a path from the certificate to an anchor whose subject equals the issuer name of the certificate. Then it checks the signature with the key of that anchor. So an anchor with the subject of a self-signed certificate and another key gives a signature error, and no unknown issuer:

- `CertificateError::UnsupportedSignatureAlgorithmForPublicKeyContext`, if the key of the anchor is of another kind than the signature. The run of the CI job showed this error.
- `CertificateError::BadSignature`, if the key is of the same kind.

Both facts come from the source of the locked versions: `rustls` 0.23.49 `src/webpki/mod.rs` and `rustls-webpki` 0.103.17 `src/error.rs`. `webpki` gives the error with the highest rank of all paths. A date error, a wrong name and a revocation rank above the two signature errors.

## Goals / Non-Goals

**Goals:**

- A pin stands in for a signature error of the chain, on each system.
- The tests force the error on each machine, with no need for a file in the trust store.

**Non-Goals:**

- No change of the roots, such as a filter for certificates that are no authority. The platform verifier owns the roots, and a root that is an authority gives the same error.
- No change of the check of the handshake signature.

## Decisions

### D1: Two signature errors of the chain are fallback causes

`is_fallback_cause` returns true for `CertificateError::BadSignature` and for `CertificateError::UnsupportedSignatureAlgorithmForPublicKeyContext`. The roots give these errors only for the chain, because the verifier checks the signature of the handshake in another function, `signature_checked`.

Both errors say that no certificate with the name of the issuer signed the certificate. That is the same fact as an unknown issuer: no trusted root stands behind the certificate. The fallback then keeps each other rule, because it checks the name first and then accepts only the pinned certificate.

`CertificateError::UnsupportedSignatureAlgorithmContext` and `CertificateError::UnsupportedSignatureAlgorithm` stay refusals. They say that the server does not know the signature algorithm of the certificate at all.

Alternatives:

- Give the test servers a root store of their own through `SSL_CERT_FILE`. The tests then pass, and a person with such a root on a machine still cannot connect.
- Remove the certificate from the image of the runner. This hides the fault in one place.
- Ask the roots again with a store that holds no certificate with the subject of the game. The platform verifier gives no access to its store.

Enforced by the tests of group 1 of the tasks.

### D2: The words of the cause

`fallback_cause` gives `no certificate with the name of its issuer signed it` for both errors. The text names no root, because the roots do not say which certificate had the name. After the second question of D3, the certificate of the game is the only certificate of the game in the path, so the words are about it.

The function `cause` loses its arm for `BadSignature`, with the text `the signature of the certificate is bad`. No path reaches that arm after D1.

Enforced by the tests of the two scenarios with no pin, which compare the text.

### D3: A signature error asks the roots again about the certificate alone

The game chooses the certificates that it sends after its own. `webpki` also tries each of them as an issuer, and it gives the error with the highest rank of all paths. So a game can add a certificate with the name of a trusted root and another key. The signature error of that path ranks above a broken name constraint, a broken path length and each other error below it. Without a second step, D1 then lets a pin stand in for a certificate that the roots refuse for another cause.

So for a signature error of D1, with one or more added certificates, `verify_server_cert` asks the base again with no added certificate. The second answer decides. The function `ask` holds the question to the base and the second question at a time inside the dates, which was a part of `verify_server_cert` before. Both questions use it, so an expired certificate gets the same second step.

With no added certificate, the only issuer of a path is a trusted root. The words of D2 are then true of the certificate of the game.

Alternative: state the limit and change no code. The spec says that a broken name constraint refuses a pinned certificate, and the owner kept that rule.

Enforced by the two tests of the requirement "The certificates that a game adds do not hide another cause".

### D4: The tests build the roots from one certificate

The tests are in `crates/mu-core/tests/tls.rs`, beside the tests of a test authority. The helper `roots` there takes the certificate of the root in place of an `Authority`, so that a test can give it a self-signed certificate. `crates/mu-fake-server/src/certificates.rs` gets `self_signed_rsa`, which makes a self-signed certificate with a new RSA key through `KeyPair::generate_for(&rcgen::PKCS_RSA_SHA256)`. The source of `rcgen` 0.14.12 `src/key_pair.rs` says that the backend `aws-lc-rs`, which the workspace turns on, makes RSA keys.

Two calls of `self_signed` with the same parameters give the same subject and two ECDSA keys. That is the case of a key of the same kind.

The test `common_name_only` in `crates/mu-cli/tests/tls.rs` stays. It runs with the roots of the system, so it shows the fault only on a machine with such a root. The Linux Rust job of CI runs on such a machine.

Alternative: a fixed RSA certificate as a file. It adds a file with a key to the repository for no gain.

## Risks / Trade-offs

- [A corrupt certificate with a pin] A certificate whose bytes changed after its authority signed it gives `BadSignature` too. → A pin is the hash of the whole certificate, so the pin of the corrupt bytes is a choice of the owner, as for each other pinned certificate.
- [A slow test] A new RSA key takes more time than an ECDSA key. → Only five tests make one, with 2048 bits.
- [A second question to the roots] A signature error with added certificates costs one more check of the chain. → It happens only for a certificate that the roots reject.

## Requirement map

| Requirement | Decision |
|---|---|
| A certificate that the roots reject shows its fingerprint | D1, D2 |
| A certificate that no certificate with the name of its issuer signed has a fallback cause | D1, D2, D4 |
| The certificates that a game adds do not hide another cause | D3 |

## Reuse

- The two new arms follow the list of named causes in `is_fallback_cause` of `crates/mu-core/src/tls.rs`.
- The words of the cause follow `fallback_cause` of `crates/mu-core/src/tls.rs`.
- `self_signed_rsa` follows `self_signed` of `crates/mu-fake-server/src/certificates.rs`, and `GameTls::also_shows` follows `GameTls::signed_by` of the same file.
- `ask` holds the question at a time inside the dates that `verify_server_cert` of `crates/mu-core/src/tls.rs` held before.
- The new tests follow `self_signed_authority_with_its_pin_connects` and `trusted_certificate_with_another_pin_is_refused` of `crates/mu-core/tests/tls.rs`.

## Invariants

- I1: A world with a pin accepts no certificate with another fingerprint, whatever error the roots give. Enforced: `crates/mu-core/src/tls.rs`. Test: `another_pin_with_a_same_name_root_is_refused` in `crates/mu-core/tests/tls.rs`.
- I2: A fallback cause never passes a certificate for another host. Enforced: `crates/mu-core/src/tls.rs`. Test: `same_name_root_does_not_pass_another_host` in `crates/mu-core/tests/tls.rs`.
- I3: No certificate that a game adds to its chain turns a refusal of the certificate alone into a fallback cause through a signature error. Enforced: `crates/mu-core/src/tls.rs`. Test: `junk_certificate_of_the_game_does_not_hide_a_broken_name_constraint` in `crates/mu-core/tests/tls.rs`.

## Not covered

- macOS with such a root in the Keychain. The platform gives its errors as text, and each such error is a fallback cause already. A test needs a change of the Keychain of the machine.
- Two trusted roots with one subject, where one root signed the certificate and its name constraint is broken, and the other root has another key. `webpki` ranks the signature error above the name constraint, so a pin then stands in. Two roots with one subject are a fault of the trust store.
- A certificate with a signature algorithm that the server does not know. It stays a refusal, and the change adds no test for it.
- A real issuer whose key the crypto provider does not pair with the signature algorithm of the certificate. The roots give the error of a key of another kind, so the certificate gets a fallback cause, and the words of D2 are not exact for it. A pin is still needed.
- A certificate whose authority is not sent and not trusted. It is an unknown issuer before and after the change, also if the authority has a name constraint.
