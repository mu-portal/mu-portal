---
verdict: approve
phase: plan
reviewed_at: 2026-12-16T15:50:52+00:00
head: 0fafd7f8fcbf3d97c0ed6d292982bea2ce4defab
round: 2
next_id: 16
lenses:
  spec-lint: ok
  plan-approach: ok
  plan-fit: ok
  plan-edges: ok
  verify: not-applicable
  second-opinion: not-applicable
---
# Review

## Questions

None.

## Intent

| item | source | requirements |
|---|---|---|
| A backup can be written as an age encrypted file, with public keys and passphrases. | goal | An encrypted backup is an age file with the lines of a plain backup; A backup can be encrypted to public keys; A backup can be encrypted with a passphrase; A backup refuses a key that it cannot use |
| A restore can read an age encrypted file. | goal | A restore detects an encrypted backup; A restore reads the secret key from a file; A restore asks for the passphrase of a backup; A restore says why it cannot open a backup; A restore refuses a damaged encrypted backup |
| The plain text of the backup never reaches the disk. | goal | The plain text of an encrypted backup never reaches the disk |
| `mu journal backup` gets three options: `--recipient <key>`, `--recipients-file <file>` and `--passphrase`. With one of them, the backup is an age file. The verb encrypts each line before it writes it, so the plain text never reaches the disk. | what-changes | An encrypted backup is an age file with the lines of a plain backup; A backup can be encrypted to public keys; A backup can be encrypted with a passphrase; The plain text of an encrypted backup never reaches the disk; A backup refuses a key that it cannot use |
| `mu journal restore` finds out by itself that a backup is an age file, and decrypts it as it sends it to the server. | what-changes | A restore detects an encrypted backup; A restore refuses a damaged encrypted backup |
| `mu journal restore` gets the option `--identity <file>`, the file with the secret key. For a backup with a passphrase, it asks for the passphrase. | what-changes | A restore reads the secret key from a file; A restore asks for the passphrase of a backup; A restore says why it cannot open a backup |
| The guide for the backup, the decision page for the journal storage and the page for stored data tell about the encryption. | what-changes | task 2.4; task 3.5; task 3.6 |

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
| 1 | plan | pass | 201e3220bfdd077b6638a19faa928db5c9109c2f | bef9b319be800a284718af1cf9678490241c092204c280410508f19f941657c5 | 82e5679d5dda | changes-requested | 15 | 0 | 0 | 0 |  |
| 2 | plan | check | 0fafd7f8fcbf3d97c0ed6d292982bea2ce4defab | 62d7ea15f17358946df4a3be1ca660575a89b756c0b089f65deea59fca89427e | 9cf8f09aab36 | approve | 0 | 0 | 0 | 0 |  |

## Judge

judge: 0 questions, 0.000 USD

## Coverage matrix

| scenario | covered by | status | verified | added |
|---|---|---|---|---|

### Not run

Plan phase: no verification runs.

## Verification runs

None.

## Dropped

None.

## Ledger

| id | first | last | severity | scope | consequence | location | disposition | basis | fixed_after | override | judge | claim |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| R-1 | 1 | 1 | blocker | in-change | unmet-requirement | ["artifact",["specs/journal-backup/spec.md","Requirement: A restore refuses a damaged encrypted backup"],"IF an encrypted backup is changed or ends early, THEN `mu journal restore` SHALL exit with status 1 and say that the backup is damaged or ends early."] | fixed | 15958b90df261dcaf9dc286429137757428c5e3f | 1 |  | severity? should-fix 0.80 | The requirement promises the damage message for every changed or cut encrypted backup, but D5 and D7 give another message for damage in the age header. A changed byte in the first 19 bytes, or a file cut inside the mark, is read as a plain backup and gives a JSON error on line 1, or 'not encrypted' with --identity. A changed version number gives the unknown format text of the crate. |
| R-2 | 1 | 1 | should-fix | in-change | wrong-behaviour | ["artifact",["design.md","D7: Each failure of the crate gets a text of mu"],"\| `UnknownFormat` and `ExcessiveWork` \| The text of the crate \|"] | fixed | 15958b90df261dcaf9dc286429137757428c5e3f | 1 |  |  | D5 and D7 treat UnknownFormat as a later age version, but the crate also gives it for a version 1 header that does not parse. A damaged backup then tells the player to upgrade, not that it is damaged. |
| R-3 | 1 | 1 | should-fix | deviates-design | wrong-behaviour | ["artifact",["design.md","D10: A restore accepts a passphrase backup of a faster machine"],"So the restore sets the limit to the work factor 22."] | fixed | 15958b90df261dcaf9dc286429137757428c5e3f | 1 |  | scope? in-change 0.68 | A fixed limit of 22 raises the crate's default (target plus 4) only where the target is below 18, and lowers it above 18. The backup cost has no such cap, so a machine with a target above 22 cannot restore its own backup. |
| R-4 | 1 | 1 | should-fix | in-change | wrong-behaviour | ["artifact",["design.md","Invariants"],"I4: No error shows the text that the user gave as a key."] | fixed | 15958b90df261dcaf9dc286429137757428c5e3f | 1 |  |  | I4 says that no error shows the text that the user gave as a key, but only --recipient is guarded. A user who gives the secret key itself to --identity or --recipients-file in place of a path gets a file error that names the path, which is the secret key. |
| R-5 | 1 | 1 | should-fix | in-change | false-test | ["artifact",["specs/journal-backup/spec.md","Scenario: An encrypted backup that ends early"],"an encrypted backup with its last 20 bytes removed"] | fixed | 15958b90df261dcaf9dc286429137757428c5e3f | 1 |  |  | The planned early-end test cuts 20 bytes from a small backup, which is one age chunk, so the crate reports InvalidData. A backup cut exactly between two 64 KiB chunks reports UnexpectedEof, and no test reaches that half of the D7 row. The test passes when the verb does not map UnexpectedEof. |
| R-6 | 1 | 1 | should-fix | in-change | false-test | ["artifact",["design.md","D7: Each failure of the crate gets a text of mu"],"This holds also for damage after the last event line, because the reader reads to the end of the file."] | fixed | 15958b90df261dcaf9dc286429137757428c5e3f | 1 |  |  | The test of I3 damages the chunk that holds the end of the last event line, so the server never gets event 5. The edge of I3 is damage after the server got every event, which D7 claims to hold. A verb that stops its read at the last event passes the planned test and restores a damaged backup. |
| R-7 | 1 | 1 | should-fix | in-change | unmet-requirement | ["artifact",["specs/journal-backup/spec.md","Requirement: A backup refuses a key that it cannot use"],"or a recipients file cannot be read or holds no key, THEN `mu journal backup` SHALL exit with status 1."] | fixed | 15958b90df261dcaf9dc286429137757428c5e3f | 1 |  |  | The requirement covers a recipients file that cannot be read, but no scenario and no planned test gives a path that does not exist. |
| R-8 | 1 | 1 | should-fix | in-change | unmet-requirement | ["artifact",["specs/journal-backup/spec.md","Requirement: A restore says why it cannot open a backup"],"and an identity file that does not read or holds no key."] | fixed | 15958b90df261dcaf9dc286429137757428c5e3f | 1 |  |  | The requirement names an identity file that does not read as a cause, but the scenarios and planned tests cover only a bad line and a file with no key. None gives a path that does not exist. |
| R-9 | 1 | 1 | suggestion | in-change |  | ["artifact",["design.md","D1: The crate `age` does the encryption"],"Four crates get a second copy in the tree: `nom`, `thiserror`, `thiserror-impl` and `toml`."] | fixed | 15958b90df261dcaf9dc286429137757428c5e3f | 1 |  | severity? should-fix 0.73 | thiserror and thiserror-impl already have two copies in the tree at head, so age does not bring the second copy. A skip reason written from D1 would name the wrong crates. |
| R-10 | 1 | 1 | suggestion | in-change |  | ["artifact",["design.md","Risks / Trade-offs"],"The guide says to keep the key away from the backup, and to try a restore."] | fixed | 15958b90df261dcaf9dc286429137757428c5e3f | 1 |  |  | The mitigation for a lost key says that the guide tells the player to keep the key away from the backup and to try a restore. No task puts either piece of advice in the guide. |
| R-11 | 1 | 1 | suggestion | in-change |  | ["artifact",["design.md","Risks / Trade-offs"],"The guide recommends a key, and a long passphrase where a key does not fit."] | fixed | 15958b90df261dcaf9dc286429137757428c5e3f | 1 |  | severity? should-fix 0.66 | The mitigation for a weak passphrase says that the guide recommends a key, and a long passphrase where a key does not fit. No task asks for this recommendation. |
| R-12 | 1 | 1 | suggestion | in-change |  | ["artifact",["specs/journal-backup/spec.md","Requirement: A restore asks for the passphrase of a backup"],"Otherwise it SHALL read one line of stdin."] | fixed | 15958b90df261dcaf9dc286429137757428c5e3f | 1 |  | severity? should-fix 0.66 | An empty passphrase has a scenario for the backup and none for the restore. The new function ask_once needs its own check of an empty answer on a terminal. |
| R-13 | 1 | 1 | suggestion | in-change |  | ["artifact",["specs/journal-backup/spec.md","Requirement: The plain text of an encrypted backup never reaches the disk"],"IF the backup fails after it starts, THEN the verb SHALL leave no file."] | fixed | 15958b90df261dcaf9dc286429137757428c5e3f | 1 |  |  | A signal such as Ctrl-C during an encrypted backup ends the verb with no cleanup, so the temporary age file stays in the directory. Neither a scenario nor Not covered names this case. |
| R-14 | 1 | 1 | suggestion | in-change |  | ["artifact",["specs/journal-backup/spec.md","Scenario: A passphrase and a key"],"the user runs the verb with `--passphrase` and `--recipients-file <dir>/keys.txt`"] | fixed | 15958b90df261dcaf9dc286429137757428c5e3f | 1 |  | severity? should-fix 0.64 | The usage error for a passphrase with a key has a scenario for --recipients-file only. If the conflict with --recipient is missing, no planned test fails. |
| R-15 | 1 | 1 | suggestion | in-change |  | ["artifact",["design.md","D5: A restore reads the kind of the file from its start"],"So an age file of a later version of the format gives the error of the crate for an unknown format, and not an error about JSON."] | fixed | 15958b90df261dcaf9dc286429137757428c5e3f | 1 |  | severity? should-fix 0.62 | D5 states the result for an age file of a later format version, but no scenario and no planned test gives such a file, and Not covered does not list it. |

## Reviewed files

| path | content | patch |
|---|---|---|
| openspec/changes/journal-backup-age/.openspec.yaml | ca578edb834e1bf9f9f9ff9d5b0a63e3f78e2891 |  |
| openspec/changes/journal-backup-age/clarify.md | a8696e5f71c17cfc0623d427a00ce32bde580534 |  |
| openspec/changes/journal-backup-age/design.md | d71d53e5e43b96fd76bc2e341d3a282d1817e6df |  |
| openspec/changes/journal-backup-age/proposal.md | 24e1a912886adcc8857289270b51bca453e82950 |  |
| openspec/changes/journal-backup-age/specs/journal-backup/spec.md | 53add4a18dd3535dce80b650a96bd326277ab427 |  |
| openspec/changes/journal-backup-age/tasks.md | sha256:3107ddfadc142f2184f2d48c8113d33ed85413655efd37b391ea7c1804a1a689 |  |
