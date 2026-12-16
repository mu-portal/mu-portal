---
verdict: changes-requested
phase: plan
reviewed_at: 2026-12-16T15:46:33+00:00
head: 201e3220bfdd077b6638a19faa928db5c9109c2f
round: 1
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
| R-1 | plan-edges | blocker | in-change | The requirement promises the damage message for every changed or cut encrypted backup, but D5 and D7 give another message for damage in the age header. A changed byte in the first 19 bytes, or a file cut inside the mark, is read as a plain backup and gives a JSON error on line 1, or 'not encrypted' with --identity. A changed version number gives the unknown format text of the crate. | specs/journal-backup/spec.md > Requirement: A restore refuses a damaged encrypted backup — "IF an encrypted backup is changed or ends early, THEN `mu journal restore` SHALL exit with status 1 and say that the bac" | Limit the damage message in the requirement to damage after the age header, and state what header damage guarantees: status 1 and an unchanged, waiting journal. Add a scenario for a backup cut inside its header after the mark, and a case for it in `an_encrypted_backup_that_ends_early` in task 3.4. List a damaged mark or version under Not covered. |  | severity? should-fix 0.80 | unmet-requirement |
| R-2 | plan-approach | should-fix | in-change | D5 and D7 treat UnknownFormat as a later age version, but the crate also gives it for a version 1 header that does not parse. A damaged backup then tells the player to upgrade, not that it is damaged. | design.md > D7: Each failure of the crate gets a text of mu — "\| `UnknownFormat` and `ExcessiveWork` \| The text of the crate \|" | In D7, give UnknownFormat a text of mu that names both causes: the backup is damaged, or a later age version made it. Let the requirement allow the header texts of D7 that name two causes. |  |  | wrong-behaviour |
| R-3 | plan-approach | should-fix | deviates-design | A fixed limit of 22 raises the crate's default (target plus 4) only where the target is below 18, and lowers it above 18. The backup cost has no such cap, so a machine with a target above 22 cannot restore its own backup. | design.md > D10: A restore accepts a passphrase backup of a faster machine — "So the restore sets the limit to the work factor 22."; scope basis: design.md > D10: A restore accepts a passphrase backup of a faster machine — "The backup keeps the default cost." | Give the backup a fixed work factor below the limit, with scrypt::Recipient::set_work_factor and Encryptor::with_recipients. State the factor and the limit of 22 in proposal.md under the choices that the owner will notice. |  | scope? in-change 0.68 | wrong-behaviour |
| R-4 | plan-edges | should-fix | in-change | I4 says that no error shows the text that the user gave as a key, but only --recipient is guarded. A user who gives the secret key itself to --identity or --recipients-file in place of a path gets a file error that names the path, which is the secret key. | design.md > Invariants — "I4: No error shows the text that the user gave as a key." | In D7 and task 3.1, refuse an --identity or --recipients-file value that starts with `AGE-SECRET-KEY-` with an error that names only the option. Add the test `a_secret_key_in_the_place_of_a_file_is_not_shown` to crates/mu-cli/tests/journal_backup.rs for both options, or narrow I4 and list the case under Not covered. |  |  | wrong-behaviour |
| R-5 | plan-edges | should-fix | in-change | The planned early-end test cuts 20 bytes from a small backup, which is one age chunk, so the crate reports InvalidData. A backup cut exactly between two 64 KiB chunks reports UnexpectedEof, and no test reaches that half of the D7 row. The test passes when the verb does not map UnexpectedEof. | specs/journal-backup/spec.md > Scenario: An encrypted backup that ends early — "an encrypted backup with its last 20 bytes removed" | In task 3.4, add a case to `an_encrypted_backup_that_ends_early`: a backup of more than 64 KiB of text with its whole last chunk removed. Assert status 1, the damage text and `still_waits`. |  |  | false-test |
| R-6 | plan-edges | should-fix | in-change | The test of I3 damages the chunk that holds the end of the last event line, so the server never gets event 5. The edge of I3 is damage after the server got every event, which D7 claims to hold. A verb that stops its read at the last event passes the planned test and restores a damaged backup. | design.md > D7: Each failure of the crate gets a text of mu — "This holds also for damage after the last event line, because the reader reads to the end of the file." | In task 3.4, add the test `damage_after_the_last_event`: pad the last line so that the text is exactly 65536 bytes, encrypt it, and append one byte to the age file. Assert status 1, the damage text and `still_waits`. Name it as a test of I3. |  |  | false-test |
| R-7 | plan-edges | should-fix | in-change | The requirement covers a recipients file that cannot be read, but no scenario and no planned test gives a path that does not exist. | specs/journal-backup/spec.md > Requirement: A backup refuses a key that it cannot use — "or a recipients file cannot be read or holds no key, THEN `mu journal backup` SHALL exit with status 1." | Add a scenario with a missing recipients file, and the test `a_missing_recipients_file` to task 2.2. Assert that stderr names the file, the status is 1, no backup exists and no server listens on the socket. |  |  | unmet-requirement |
| R-8 | plan-edges | should-fix | in-change | The requirement names an identity file that does not read as a cause, but the scenarios and planned tests cover only a bad line and a file with no key. None gives a path that does not exist. | specs/journal-backup/spec.md > Requirement: A restore says why it cannot open a backup — "and an identity file that does not read or holds no key." | Add a scenario with a missing identity file, and the test `a_missing_identity_file` to task 3.3. Assert that stderr names the file and the status is 1. |  |  | unmet-requirement |
| R-9 | plan-approach | suggestion | in-change | thiserror and thiserror-impl already have two copies in the tree at head, so age does not bring the second copy. A skip reason written from D1 would name the wrong crates. | design.md > D1: The crate `age` does the encryption — "Four crates get a second copy in the tree: `nom`, `thiserror`, `thiserror-impl` and `toml`." | Say in D1 that nom and toml get a second copy, and that the skip reason of thiserror 1 also names the crates that pull it today, such as filedescriptor. |  | severity? should-fix 0.73 |  |
| R-10 | plan-approach | suggestion | in-change | The mitigation for a lost key says that the guide tells the player to keep the key away from the backup and to try a restore. No task puts either piece of advice in the guide. | design.md > Risks / Trade-offs — "The guide says to keep the key away from the backup, and to try a restore." | Add both pieces of advice to task 2.4 and to its read check. |  |  |  |
| R-11 | plan-approach | suggestion | in-change | The mitigation for a weak passphrase says that the guide recommends a key, and a long passphrase where a key does not fit. No task asks for this recommendation. | design.md > Risks / Trade-offs — "The guide recommends a key, and a long passphrase where a key does not fit." | Add the recommendation to task 2.4 and to its read check. |  | severity? should-fix 0.66 |  |
| R-12 | plan-edges | suggestion | in-change | An empty passphrase has a scenario for the backup and none for the restore. The new function ask_once needs its own check of an empty answer on a terminal. | specs/journal-backup/spec.md > Requirement: A restore asks for the passphrase of a backup — "Otherwise it SHALL read one line of stdin." | Add the test `an_empty_restore_passphrase` to task 3.2 with an empty stdin. Assert status 1 and the text that stdin gave no passphrase. |  | severity? should-fix 0.66 |  |
| R-13 | plan-edges | suggestion | in-change | A signal such as Ctrl-C during an encrypted backup ends the verb with no cleanup, so the temporary age file stays in the directory. Neither a scenario nor Not covered names this case. | specs/journal-backup/spec.md > Requirement: The plain text of an encrypted backup never reaches the disk — "IF the backup fails after it starts, THEN the verb SHALL leave no file." | List a backup that a signal ends under Not covered, and say that the file that stays holds only age data. |  |  |  |
| R-14 | plan-edges | suggestion | in-change | The usage error for a passphrase with a key has a scenario for --recipients-file only. If the conflict with --recipient is missing, no planned test fails. | specs/journal-backup/spec.md > Scenario: A passphrase and a key — "the user runs the verb with `--passphrase` and `--recipients-file <dir>/keys.txt`" | In task 2.3, let `a_backup_passphrase_with_a_key` run one time with each of the two key options. |  | severity? should-fix 0.64 |  |
| R-15 | plan-edges | suggestion | in-change | D5 states the result for an age file of a later format version, but no scenario and no planned test gives such a file, and Not covered does not list it. | design.md > D5: A restore reads the kind of the file from its start — "So an age file of a later version of the format gives the error of the crate for an unknown format, and not an error abo" | Add a case to `the_start_of_a_file_gives_its_kind` in task 3.1 with the first line `age-encryption.org/v2`, and assert that the open gives the unknown format error. |  | severity? should-fix 0.62 |  |

## Repeats

None.

## Accepted

None.

## Rounds

| round | phase | kind | head | digest | specs | verdict | new | repeats | regressions | resolved | decision |
|---|---|---|---|---|---|---|---|---|---|---|---|
| 1 | plan | pass | 201e3220bfdd077b6638a19faa928db5c9109c2f | bef9b319be800a284718af1cf9678490241c092204c280410508f19f941657c5 | 82e5679d5dda | changes-requested | 15 | 0 | 0 | 0 |  |

## Judge

judge: 30 questions, 0.001 USD

## Coverage matrix

| scenario | covered by | status | verified | added |
|---|---|---|---|---|

### Not run

Plan phase: no verification runs.

## Verification runs

None.

## Dropped

None.

## Lens notes

- plan-approach: The claims about the crate were read in the source of age 0.13.0 and age-core 0.13.0 in the local cargo registry. The stream, the key parsers, the error kinds and the features match D1 to D7, apart from pap-1 and pap-2.
- plan-approach: Not checked, because it needs a run: the results of cargo deny with the crate, the advisory RUSTSEC-2026-0374, the count of about 70 crates, and the trial with the age tool.
- plan-approach: IdentityFile::from_buffer accepts a file with only comments and gives no error, and the crate gives no file name for an empty list of recipients. So mu itself must check for a file with no key. The scenarios and the tasks 2.2 and 3.3 ask for it, and no decision says it.
- plan-approach: A change in the first bytes of an age file removes the mark, so D5 reads the file as a plain backup. With --identity, the error then says that the backup is not encrypted.
- plan-approach: The main spec says with no condition that a backup is JSON Lines with the header as its first line. The delta only adds requirements, so after the archive that sentence is false for an encrypted backup.
- plan-approach: The owner has not confirmed the answers in clarify.md. The file says so, and the plan waits for the owner.
- plan-edges: I1: No file that an encrypted backup writes holds plain text \| enforced at crates/mu-cli/src/journal_verb.rs \| boundary test an_encrypted_backup_writes_only_age_data, which reads the directory in the middle of the stream
- plan-edges: I2: A failed encrypted backup leaves no file \| enforced at crates/mu-cli/src/journal_verb.rs \| boundary test a_failed_encrypted_stream_leaves_no_file, see ped-7 for a signal
- plan-edges: I3: A backup that does not decrypt to its end changes no journal \| enforced at crates/mu-cli/src/journal_verb.rs and the server, which finishes a restore only at the end of the stream \| boundary test damage_after_good_lines, see ped-3 and ped-4
- plan-edges: I4: No error shows the text that the user gave as a key \| enforced at crates/mu-cli/src/backup_age.rs \| boundary test for --recipient and file content only, see ped-2
- plan-edges: I5: A key problem starts no server and makes no file \| enforced by the step order of D6 \| boundary test a_secret_key_as_a_recipient_is_not_shown, see ped-5
- plan-edges: I6: A restore with no server asks for no passphrase \| enforced by the step order of D6 \| boundary test no_server_asks_for_no_restore_passphrase
- plan-edges: I7: A passphrase is never mixed with public keys \| enforced at the clap conflict of D2 \| boundary test a_backup_passphrase_with_a_key, see ped-8
- plan-edges: I8: Each other start of a file is a plain backup \| enforced by D5 \| boundary test the_start_of_a_file_gives_its_kind, with a file shorter than a mark
- plan-edges: I9: A restore refuses a work factor above 22 \| enforced by D10 \| boundary test none, and Not covered lists the case. The crate compares the factor with the limit before it does the work, so a test of one past the limit is quick, unlike the reason that the design gives.
- plan-edges: Past the limit of 10 findings, two unlisted edges remain: a text form backup with a blank line or a byte order mark before its first marker, which D5 reads as plain, and a value typed after --passphrase, which clap takes as the file argument or repeats in its usage error.
- plan-edges: No enforcement script exists yet, so no probe ran. The facts about the crate come from a read of the source of age 0.13.0.
- plan-fit: Reuse rows fit: age crate in workspace deps as jsonschema did, ask_once beside ask in password.rs, new module beside backup_format.rs, PtyVerb tests. The design uses age::secrecy while the workspace already pins secrecy 0.10.3; same major, so no second type is expected. Check at apply time that the versions unify.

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
| openspec/changes/journal-backup-age/clarify.md | 0075971d8281cbc77bb39f9681b6bdc6ce0b1947 |  |
| openspec/changes/journal-backup-age/design.md | 216319de982d8586d152b1087880befbd09ca8be |  |
| openspec/changes/journal-backup-age/proposal.md | 69e605f9a60b5185763dda5a26b2532b5fc60513 |  |
| openspec/changes/journal-backup-age/specs/journal-backup/spec.md | b69310c8bc2892ca17d1e77b3270636dd1c4d637 |  |
| openspec/changes/journal-backup-age/tasks.md | sha256:0baba246b3532d36ae5427afa4cd161baa284caceb95600880f8f4e94da4d651 |  |
