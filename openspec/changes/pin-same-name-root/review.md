---
verdict: approve
phase: implementation
plan: skipped
reviewed_at: 2026-12-30T20:39:56+00:00
head: bd1a7248d81aadc137702890ada9e4720a7b1b10
round: 2
next_id: 1
lenses:
  spec-lint: not-applicable
  plan-approach: not-applicable
  plan-fit: not-applicable
  plan-edges: not-applicable
  verify: ok
  second-opinion: not-applicable
---
# Review

## Findings

| id | lens | severity | scope | claim | evidence | action | mark | judge | consequence |
|---|---|---|---|---|---|---|---|---|---|

## Repeats

None.

## Accepted

None.

## Rounds

| round | phase | kind | head | digest | specs | verdict | new | repeats | regressions | resolved | decision |
|---|---|---|---|---|---|---|---|---|---|---|---|
| 1 | plan | check | 6bcf12dac5a311637b5f6f2502c9fe83859d2db3 | c69e437e30fe5ad44da102aa1f9424ede5a0cf0403bb2ab4ad1115d1be600571 | 8b61437bf7ed | approve | 0 | 0 | 0 | 0 |  |
| 2 | implementation | pass | bd1a7248d81aadc137702890ada9e4720a7b1b10 | 4689bcf6893dbffe8a7a37d377a0ea6a67cdcf8d7b36a88f670fb7d014d0855b | de1abaf6f360 | approve | 0 | 0 | 0 | 0 |  |

## Judge

judge: 0 questions, 0.000 USD

## Requirements

| requirement | grade | evidence | reason | round |
|---|---|---|---|---|
| A certificate that the roots reject shows its fingerprint | MET | crates/mu-core/src/tls.rs:607 — "error if is_chain_signature_error(error) => true,"; crates/mu-core/src/tls.rs:550 — "the roots of the system do not trust the certificate: {cause}. Its SHA-256"; crates/mu-cli/tests/tls.rs:284 — "text.starts_with(&format!("the connect failed: 127.0.0.1:{port}:")) && text.contains(&line),"; crates/mu-cli/tests/tls.rs:309 — "assert_eq!((form(pin), pin), (form(openssl), pin_of(&signed).as_str()));"; crates/mu-core/src/tls.rs:886 — "assert_eq!(Fingerprint::of(&der).to_string(), expected);" |  | 2 |
| A certificate that no certificate with the name of its issuer signed has a fallback cause | MET | crates/mu-core/src/tls.rs:576 — "CertificateError::BadSignature"; crates/mu-core/src/tls.rs:577 — "\| CertificateError::UnsupportedSignatureAlgorithmForPublicKeyContext { .. },"; crates/mu-core/src/tls.rs:658 — ""no certificate with the name of its issuer signed it".to_owned()"; crates/mu-core/tests/tls.rs:218 — "connect_and_read(&transport(&listening, roots(&root.der, Vec::new()), pin)).await;"; crates/mu-core/tests/tls.rs:231 — "the roots of the system do not trust the certificate: no \\"; crates/mu-core/tests/tls.rs:276 — "the certificate is not the pinned one: the pin is SHA-256 \\"; crates/mu-core/tests/tls.rs:293 — "&& text.contains("other.example.org"),"; crates/mu-core/tests/tls.rs:342 — "connect_and_read(&transport(&listening, roots(&root.der, Vec::new()), pin)).await;" |  | 2 |
| The certificates that a game adds do not hide another cause | MET | crates/mu-core/src/tls.rs:719 — "&& matches!(&answer, Answer::Rejected(error) if is_chain_signature_error(error))"; crates/mu-core/src/tls.rs:721 — "answer = self.ask(end_entity, &[], server_name, ocsp_response, now);"; crates/mu-core/tests/tls.rs:304 — "let tls = GameTls::new(&signed).also_shows(Authority::new().der);"; crates/mu-core/tests/tls.rs:315 — ""the connect failed: {}: the certificate is refused:","; crates/mu-core/tests/tls.rs:330 — "valid_between(&mut params, -30, -1);" |  | 2 |

## Coverage matrix

| scenario | covered by | status | verified | added |
|---|---|---|---|---|
| A self-signed certificate with no pin | [{"file":"crates/mu-cli/tests/tls.rs","test":"self_signed_with_no_pin_shows_the_line"}] | covered | pass | 2 |
| The form of the fingerprint | [{"file":"crates/mu-cli/tests/tls.rs","test":"the_line_has_the_form_of_openssl"},{"file":"crates/mu-core/src/tls.rs","test":"tls::tests::fingerprint_form"}] | covered | pass | 2 |
| A pinned certificate and a root with another kind of key | [{"file":"crates/mu-core/tests/tls.rs","test":"pin_with_a_same_name_root_of_another_key_kind_connects"}] | covered | pass | 2 |
| A pinned certificate and a root with the same kind of key | [{"file":"crates/mu-core/tests/tls.rs","test":"pin_with_a_same_name_root_of_the_same_key_kind_connects"}] | covered | pass | 2 |
| No pin and a root with another kind of key | [{"file":"crates/mu-core/tests/tls.rs","test":"no_pin_with_a_same_name_root_of_another_key_kind_shows_the_pin_line"}] | covered | pass | 2 |
| No pin and a root with the same kind of key | [{"file":"crates/mu-core/tests/tls.rs","test":"no_pin_with_a_same_name_root_of_the_same_key_kind_shows_the_pin_line"}] | covered | pass | 2 |
| Another pin and a root with the same name | [{"file":"crates/mu-core/tests/tls.rs","test":"another_pin_with_a_same_name_root_is_refused"}] | covered | pass | 2 |
| A pinned certificate for another host and a root with the same name | [{"file":"crates/mu-core/tests/tls.rs","test":"same_name_root_does_not_pass_another_host"}] | covered | pass | 2 |
| An expired pinned certificate and a root with the same name | [{"file":"crates/mu-core/tests/tls.rs","test":"expired_pin_with_a_same_name_root_connects"}] | covered | pass | 2 |
| A broken name constraint and an added certificate | [{"file":"crates/mu-core/tests/tls.rs","test":"junk_certificate_of_the_game_does_not_hide_a_broken_name_constraint"}] | covered | pass | 2 |
| An expired certificate with a broken name constraint and an added certificate | [{"file":"crates/mu-core/tests/tls.rs","test":"junk_certificate_of_the_game_does_not_hide_a_broken_name_constraint_after_the_dates"}] | covered | pass | 2 |

### Not run

None.

## Verification runs

- exit 0: `cargo nextest run -p mu-core --test tls --locked` (round 2)
- exit 0: `cargo nextest run -p mu-core --locked` (round 2)
- exit 0: `mise run lint:changes` (round 2)
- exit 0: `mise run docs:check` (round 2)
- exit 0: `mise run check` (round 2)
- exit 0: `cargo nextest run -p mu-cli --test tls --locked -E 'test(=self_signed_with_no_pin_shows_the_line)'` (round 2)
- exit 0: `cargo nextest run -p mu-cli --test tls --locked -E 'test(=the_line_has_the_form_of_openssl)'` (round 2)
- exit 0: `cargo nextest run -p mu-core --lib --locked -E 'test(=tls::tests::fingerprint_form)'` (round 2)
- exit 0: `cargo nextest run -p mu-core --test tls --locked -E 'test(=pin_with_a_same_name_root_of_another_key_kind_connects)'` (round 2)
- exit 0: `cargo nextest run -p mu-core --test tls --locked -E 'test(=pin_with_a_same_name_root_of_the_same_key_kind_connects)'` (round 2)
- exit 0: `cargo nextest run -p mu-core --test tls --locked -E 'test(=no_pin_with_a_same_name_root_of_another_key_kind_shows_the_pin_line)'` (round 2)
- exit 0: `cargo nextest run -p mu-core --test tls --locked -E 'test(=no_pin_with_a_same_name_root_of_the_same_key_kind_shows_the_pin_line)'` (round 2)
- exit 0: `cargo nextest run -p mu-core --test tls --locked -E 'test(=another_pin_with_a_same_name_root_is_refused)'` (round 2)
- exit 0: `cargo nextest run -p mu-core --test tls --locked -E 'test(=same_name_root_does_not_pass_another_host)'` (round 2)
- exit 0: `cargo nextest run -p mu-core --test tls --locked -E 'test(=expired_pin_with_a_same_name_root_connects)'` (round 2)
- exit 0: `cargo nextest run -p mu-core --test tls --locked -E 'test(=junk_certificate_of_the_game_does_not_hide_a_broken_name_constraint)'` (round 2)
- exit 0: `cargo nextest run -p mu-core --test tls --locked -E 'test(=junk_certificate_of_the_game_does_not_hide_a_broken_name_constraint_after_the_dates)'` (round 2)

## Dropped

None.

## Lens notes

- verify: unlisted-edge: a pinned certificate breaks the name constraint of its trusted authority, and the game adds an expired certificate with the name of that authority. By a read of rustls-webpki 0.103.17, the date error of the added certificate (rank 290) hides the name constraint (rank 230). The second question runs only for a signature error, so the date error is a fallback cause and the pin connects. An added certificate with a wrong key purpose (rank 240) has the same effect. The code before the change does this too, and the new requirement and I3 are limited to a signature error, so no stated requirement gives a wrong result. No run proves this.
- verify: The sentence `an added certificate cannot hide a broken name constraint` in docs/src/content/docs/decisions/tls.md is true only for the signature error that the sentences before it name.
- verify: Task 1.1 names D3 for the helper `roots` and `self_signed_rsa`, but D4 of design.md holds that decision.
- verify: The doc comments of `is_chain_signature_error` and `is_fallback_cause` in crates/mu-core/src/tls.rs (lines 569, 589 and 592) have uneven line breaks.
- verify: The wait of `refusal_text` is sound. The world is in the state Connecting before `connect_at_start` returns. The session sets Disconnected and appends the event in one poll with no await, and the tests use the current-thread runtime.
- verify: The Linux CI run of `common_name_only` that task 3.1 names is not in verification-runs.txt. No grade rests on it.

## Ledger

| id | first | last | severity | scope | consequence | location | disposition | basis | fixed_after | override | judge | claim |
|---|---|---|---|---|---|---|---|---|---|---|---|---|

## Reviewed files

| path | content | patch |
|---|---|---|
| .changes/unreleased/Fixed-20261230-150931.526.yaml | b2625b4bc5c120850cfbb692d7284fc5642e503a | sha256:5bbfe6243e6d6e752e81c957e942053ed2dc99e53d42b5cb46e8490c1a362e09 |
| crates/mu-core/src/tls.rs | 1019b6ef84e9c52504d3136b538a34ba93687b81 | sha256:3c4b309adffa191e0b0fc1129e0cdae4639afb1789dd1dd7e0bfb5861cc6c86b |
| crates/mu-core/tests/tls.rs | a414f6efaa4ea2c72922ff62b0ec6d591079a40b | sha256:ae70b31bbca429eb8397ea66fa19d815de72c0ae4849be81f9df5e4cc0a785c6 |
| crates/mu-fake-server/src/certificates.rs | 5dbaa46750a9d6346f98cc4afcab4a93116904b1 | sha256:45e3ce377e100ac332b1b5fec0a6c2c26d8fa63e47ec81fc505e2325c8ae41ff |
| docs/src/content/docs/decisions/tls.md | 7ee185624bf47763908f24b3f02f15fac1bb458f | sha256:aab54df200b953a1d83d69976f0fcb170851cf34886fb7ddbce4004416e72fff |
| docs/src/content/docs/guides/configuration.md | 37c168fed2a7a032ceee495342a13589c830d012 | sha256:c4831aab80a1f778d6c1565ec2d470f71944f19fb8104fe88f19a60785fd83dd |
| openspec/changes/pin-same-name-root/.openspec.yaml | 3081b8189d895a6636d623a0a3c5068ba49f2a51 |  |
| openspec/changes/pin-same-name-root/clarify.md | c3828e2cc57e7e029acc58512bbbd7dafec03399 |  |
| openspec/changes/pin-same-name-root/design.md | 6f8a450c80d7bee5374771d2be917c2df7b33089 |  |
| openspec/changes/pin-same-name-root/explore.md | b65a12121de3202bfb438d95e67ae583dab0c0f8 |  |
| openspec/changes/pin-same-name-root/proposal.md | d9e298706c9de5f181e6057376c681d850c26170 |  |
| openspec/changes/pin-same-name-root/specs/world-tls/spec.md | fc2e5b8ccaeceef2f37dfb1567d5130b8f3416be |  |
| openspec/changes/pin-same-name-root/tasks.md | sha256:9be808517712a1fde9888f65dfbfc4efe8cff58562a34189c521aeccc74b5074 |  |
| openspec/review.json | absent |  |

## Plan review (2026-12-30)

Verdict approve at head 6bcf12dac5a311637b5f6f2502c9fe83859d2db3.

### Findings

| id | lens | severity | scope | claim | evidence | action | mark | judge | consequence |
|---|---|---|---|---|---|---|---|---|---|

### Coverage matrix

| scenario | covered by | status | verified | added |
|---|---|---|---|---|

### Not run

Plan phase: no verification runs.
