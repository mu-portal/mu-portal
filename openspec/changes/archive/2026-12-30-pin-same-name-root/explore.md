---
name: pin-same-name-root
mode: short
status: adopted
recall: done
---
# Exploration: pin-same-name-root

## Problem

Question: A trusted root has the same name as the certificate of a game, and another key, so the roots reject the certificate. Can a pin stand in for this cause?

Why: The owner of a game with a pinned self-signed certificate cannot connect on a machine whose trust store holds a root with the same subject. Debian and Ubuntu make such a root, `/etc/ssl/certs/ssl-cert-snakeoil.pem`, with the host name of the machine at install time as its common name. The Linux Rust job of CI fails for this cause on a runner whose image holds one for `localhost`.

If nothing is done: The world is refused with a signature error and no line that names a pin, and the test `common_name_only` fails on each such machine.

- K1: A pin still accepts only the certificate with its fingerprint.
- K2: A cause that is not a fallback cause, such as a revocation or a broken name constraint, still refuses a pinned certificate.

## Assumptions

| id | assumption | if false | status | evidence | memory |
|---|---|---|---|---|---|
| A1 | The verifier loads each certificate in `/etc/ssl/certs` as a trusted root, also one that is no authority | The cause is another one | tested | CI run 52828437178 lists `ssl-cert-snakeoil.pem` with `CN=localhost`, RSA and `CA:FALSE`. Run 52826786458 shows the refusal `UnsupportedSignatureAlgorithmForPublicKeyContext` with an RSA public key. `rustls-native-certs` 0.8.5 `src/lib.rs` loads the directory | none: a fact of a dependency, not a decision |
| A2 | A root with the same name and the same kind of key gives `CertificateError::BadSignature` | The second case needs another error | tested | `rustls` 0.23.49 `src/webpki/mod.rs:86` maps `InvalidSignatureForPublicKey` to `BadSignature`, and line 98 maps the other case | none: a fact of a dependency, not a decision |
| A3 | On macOS such an error already falls back, because the platform gives it as text | macOS needs its own case | accepted | `is_fallback_cause` in `crates/mu-core/src/tls.rs` returns true on Apple for an error with no name. Not run on a Mac with such a root | none: no hard choice depends on it |

## Choices

| id | question | answer | decided | hard | notice | shown |
|---|---|---|---|---|---|---|
| C1 | Which errors of the roots become a fallback cause? | Both: a root with the same name and another kind of key, and one with the same kind of key and another key | operator | no | yes | yes |
| C2 | What does a world with no pin get for such a certificate? | The refusal of a fallback cause, with the line `pin = "<fingerprint>"` | operator | no | yes | yes |
| C3 | Does the change remove the snakeoil certificate from the runner, or change the test to avoid `localhost`? | No. The fix in `mu` makes the test pass | agent | no | no | yes |

## Triggers

| trigger | answer | reason |
|---|---|---|
| stores | no | The change stores nothing. It changes one check of a handshake |
| adds | no | It adds two cases to a match that exists, and tests with the test authority that exists |
| hard | no | The two cases are removed in one commit, and no stored data depends on them |
| visible | yes | |
| breaks | no | It removes no behavior. A refusal becomes a connect only for a pinned certificate |

## Walkthrough

- A machine has a trusted root with the subject `CN=game.example.org`, and the game shows a self-signed certificate with the same subject and another key.
- The world has no pin. `mu` refuses the connect, and the disconnect event says that the roots do not trust the certificate and shows the line `pin = "<fingerprint>"`. Before the change, it showed only a signature error.
- The owner adds the line to the table `tls` of the world and connects again. The world connects. Before the change, the same signature error refused it.
- The game later shows another certificate. `mu` refuses it and names the pin and the new fingerprint, as today.

## Attack

| check | looked at | found |
|---|---|---|
| premise | A1 to A3, C1, `is_fallback_cause` and `fallback` in `crates/mu-core/src/tls.rs`. Nothing is stored | none |
| old-data | The change reads no stored data. A pin in a world file keeps its meaning | none |
| evidence | A1 against the two CI logs, A2 against the source of rustls, the answers of C1 and C2 against the yes of the operator to the round of three questions | none |
| cells | C1 and C2 are one match arm each. C3 is not seen in use | none |
| undecided | The walkthrough against C1 and C2 | none |
| unasked | C3 keeps the runner and the test as they are | none |
| prior-art | No search ran, because `adds` is no | none |
| contradiction | K2 against C1: a bad signature of a chain is no revocation and no name constraint. The signature of the handshake is another check, `signature_checked`, and it stays | none |

## Objections

None.

## Not yet specified

None.
