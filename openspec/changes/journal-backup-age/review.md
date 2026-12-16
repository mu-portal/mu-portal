---
verdict: changes-requested
phase: implementation
reviewed_at: 2026-12-16T16:07:54+00:00
head: e6e5e3166bae23cb5f837a00a199756eede66553
round: 3
next_id: 22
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
| R-4 | verify | blocker | deviates-design | The guard looks only at the start of the path. `--identity "$(cat mu-key.txt)"` gives the text of an age-keygen file, which starts with `# created:`. The open then fails, and the error prints the whole value with the secret key. `--recipients-file` has the same fault, because both options use this guard. | crates/mu-cli/src/backup_age.rs:114 — "if start.is_some_and(\|start\| start.eq_ignore_ascii_case(SECRET_KEY_START.as_bytes())) {"; scope basis: design.md > D7: Each failure of the crate gets a text of mu — "The verb refuses a path that starts with `AGE-SECRET-KEY-`, with no regard to the case of the letters" | In no_secret_key, refuse a value that holds AGE-SECRET-KEY- at any place, with no regard to case. Change the sentence of D7 to match. Add the text of a key file with its comment lines as a case of a_secret_key_in_the_place_of_a_file_is_not_shown, for both options, and assert that stderr does not hold the key. | regression | scope? in-change 0.94 | unmet-requirement |
| R-16 | verify | blocker | in-change | two_backup_passphrases_that_differ still passes when the check of the two answers is removed. The verb then starts a server on none.sock, which inherits MU_JOURNAL_KIND=memory from the test. That server refuses the backup, so the status is also 1 and no file exists. | crates/mu-cli/tests/journal_backup.rs:1173 — "assert_eq!(verb.exit_code().await, 1);" | Assert that the output of the terminal holds `the two answers differ`, and that the socket none.sock does not exist. |  |  | false-test |
| R-17 | verify | blocker | in-change | Sealed::refuses drops its server with no wait for the exit, and two tests then start a second server on the same socket. Order that fails: the drop sends SIGKILL, the new server tries the socket lock before the old process is gone, it exits with `a server already serves`, and start() panics. | crates/mu-cli/tests/journal_backup.rs:1010 — "still_waits(&server).await;" | End Sealed::refuses with `stop(server).await`, which waits for the exit of the process. This repairs an_encrypted_backup_that_ends_early and a_secret_key_in_the_place_of_a_file_is_not_shown. |  |  | false-test |
| R-18 | verify | blocker | in-change | Task 4.2 is not done. Its command `mise run check` exits 0 in the verification runs of this head, so only the run after the fixes and the tick are missing. | tasks.md > 4. Review and the checks of the workspace — "- [ ] 4.2 Make sure that every check of the workspace passes. Verify with `mise run check`. Covers: none" | Run `mise run check` after the last fix of this review, and tick 4.2 when it exits 0. |  |  | unmet-requirement |
| R-19 | verify | blocker | in-change | the requirement 'A backup can be encrypted with a passphrase' is PARTIAL: The code holds. The only test of the scenario `Two answers that differ` passes without the check of the answers, because the server that the verb then starts keeps its journal in memory and refuses the backup with the same status and no file (ver-2). | review > requirement — "A backup can be encrypted with a passphrase" | change the code or the test so that the requirement is met, or change the delta spec |  |  | unmet-requirement |
| R-20 | verify | blocker | in-change | the requirement 'A backup refuses a key that it cannot use' is PARTIAL: The requirement says: `It SHALL NOT show the text that the user gave as a key.` For `--recipients-file "$(cat mu-key.txt)"`, the value starts with `# created:`, so the guard lets it through, and the error of the read prints the value with the secret key (ver-1). Each scenario itself holds and has a test. | review > requirement — "A backup refuses a key that it cannot use" | change the code or the test so that the requirement is met, or change the delta spec |  |  | unmet-requirement |
| R-21 | verify | blocker | in-change | the requirement 'A restore says why it cannot open a backup' is PARTIAL: The requirement says: `The error SHALL NOT show a secret key.` For `--identity "$(cat mu-key.txt)"`, the value starts with `# created:`, so the guard lets it through, and the error of the open prints the value with the secret key (ver-1). Each scenario itself holds and has a test. | review > requirement — "A restore says why it cannot open a backup" | change the code or the test so that the requirement is met, or change the delta spec |  |  | unmet-requirement |

## Repeats

None.

## Accepted

None.

## Rounds

| round | phase | kind | head | digest | specs | verdict | new | repeats | regressions | resolved | decision |
|---|---|---|---|---|---|---|---|---|---|---|---|
| 1 | plan | pass | 201e3220bfdd077b6638a19faa928db5c9109c2f | bef9b319be800a284718af1cf9678490241c092204c280410508f19f941657c5 | 82e5679d5dda | changes-requested | 15 | 0 | 0 | 0 |  |
| 2 | plan | check | 0fafd7f8fcbf3d97c0ed6d292982bea2ce4defab | 62d7ea15f17358946df4a3be1ca660575a89b756c0b089f65deea59fca89427e | 9cf8f09aab36 | approve | 0 | 0 | 0 | 0 |  |
| 3 | implementation | pass | e6e5e3166bae23cb5f837a00a199756eede66553 | 13eff25219097371c79398fbd22d459ed5fb210827a34c0d01b06ae27412148a | 9cf8f09aab36 | changes-requested | 6 | 0 | 1 | 14 |  |

## Judge

judge: 8 questions, 0.000 USD

## Requirements

| requirement | grade | evidence | reason | round |
|---|---|---|---|---|
| An encrypted backup is an age file with the lines of a plain backup | MET | crates/mu-cli/src/journal_verb.rs:131 — "Some(encryptor) => encryptor.wrap_output(out).map(Self::Encrypted),"; crates/mu-cli/src/journal_verb.rs:87 — "Ok(_) => return Err(format!("{shown}: something is at the path")),"; crates/mu-cli/tests/journal_backup.rs:1118 — "(text.lines().count(), header["version"].as_u64()),"; crates/mu-cli/tests/journal_backup.rs:1132 — "assert!(!shown.contains("passphrase for"), "{shown}");" |  | 3 |
| A backup can be encrypted to public keys | MET | crates/mu-cli/src/backup_age.rs:69 — "recipients.extend(recipients_of(path)?);"; crates/mu-cli/src/backup_age.rs:96 — ".filter(\|(_, line)\| !line.is_empty() && !line.starts_with('#'))"; crates/mu-cli/tests/journal_backup.rs:1077 — "same_lines(&decrypted(&file, &sealed.key), &sealed.text());"; crates/mu-cli/tests/journal_backup.rs:1099 — "same_lines(&decrypted(&file, identity), &sealed.text());" |  | 3 |
| A backup can be encrypted with a passphrase | PARTIAL | crates/mu-cli/src/backup_age.rs:58 — "let passphrase = password::ask(PASSPHRASE, &file.display().to_string())"; crates/mu-cli/src/password.rs:41 — "if first != again {"; crates/mu-cli/tests/journal_backup.rs:1147 — "same_lines(&decrypted(&file, &identity), &sealed.text());"; crates/mu-cli/tests/journal_backup.rs:1173 — "assert_eq!(verb.exit_code().await, 1);" | The code holds. The only test of the scenario `Two answers that differ` passes without the check of the answers, because the server that the verb then starts keeps its journal in memory and refuses the backup with the same status and no file (ver-2). | 3 |
| The plain text of an encrypted backup never reaches the disk | MET | crates/mu-cli/src/journal_verb.rs:150 — "Self::Encrypted(out) => out.write(buf),"; crates/mu-cli/src/journal_verb.rs:220 — "temporary.persist_noclobber(file).map_err(\|error\| {"; crates/mu-cli/src/journal_verb.rs:481 — "assert!(!bytes.windows(6).any(\|window\| window == b"marker"));"; crates/mu-cli/src/journal_verb.rs:510 — "("the stream ended", Vec::new())" |  | 3 |
| A backup refuses a key that it cannot use | PARTIAL | crates/mu-cli/src/backup_age.rs:114 — "if start.is_some_and(\|start\| start.eq_ignore_ascii_case(SECRET_KEY_START.as_bytes())) {"; crates/mu-cli/src/backup_age.rs:93 — "let text = std::fs::read_to_string(path).map_err(\|error\| format!("{shown}: {error}"))?;"; crates/mu-cli/tests/journal_backup.rs:1469 — "assert!(!stderr(&output).contains(&key), "{}", stderr(&output));" | The requirement says: `It SHALL NOT show the text that the user gave as a key.` For `--recipients-file "$(cat mu-key.txt)"`, the value starts with `# created:`, so the guard lets it through, and the error of the read prints the value with the secret key (ver-1). Each scenario itself holds and has a test. | 3 |
| A restore detects an encrypted backup | MET | crates/mu-cli/src/backup_age.rs:153 — "let encrypted = start.starts_with(BINARY_MARK) \|\| start.starts_with(TEXT_MARK);"; crates/mu-cli/src/backup_age.rs:295 — "assert_eq!(kind(plain), Ok("plain"), "{plain:?}");"; crates/mu-cli/tests/journal_backup.rs:1317 — "stdout(&output).contains("5 events restored"),"; crates/mu-cli/tests/journal_backup.rs:1331 — "sealed.refuses_with_key(&file, "line 4").await;" |  | 3 |
| A restore reads the secret key from a file | MET | crates/mu-cli/src/backup_age.rs:244 — "let identities = IdentityFile::from_buffer(BufReader::new(file))"; crates/mu-cli/src/backup_age.rs:189 — "identities.extend(identities_of(path)?);"; crates/mu-cli/tests/journal_backup.rs:1266 — "same_lines(&std::fs::read_to_string(&again).unwrap(), &sealed.text());"; crates/mu-cli/tests/journal_backup.rs:1289 — ".restores(&file, &["--identity", "/dev/stdin"], &secret(&sealed.key))" |  | 3 |
| A restore asks for the passphrase of a backup | MET | crates/mu-cli/src/backup_age.rs:211 — "let passphrase = password::ask_once(PASSPHRASE, &shown.to_string())"; crates/mu-cli/src/journal_verb.rs:258 — "let mut lines = backup.open(file, &identities)?.lines();"; crates/mu-cli/tests/journal_backup.rs:1354 — "assert!(!shown.contains(PASSPHRASE), "{shown}");"; crates/mu-cli/tests/journal_backup.rs:1376 — "assert!(!shown.contains("passphrase for"), "{shown}");" |  | 3 |
| A restore says why it cannot open a backup | PARTIAL | crates/mu-cli/src/backup_age.rs:114 — "if start.is_some_and(\|start\| start.eq_ignore_ascii_case(SECRET_KEY_START.as_bytes())) {"; crates/mu-cli/src/backup_age.rs:242 — "let file = std::fs::File::open(path).map_err(\|error\| format!("{shown}: {error}"))?;"; crates/mu-cli/tests/journal_backup.rs:1396 — ".refuses(&file, &args, "", "no identity opens the backup")"; crates/mu-cli/tests/journal_backup.rs:1469 — "assert!(!stderr(&output).contains(&key), "{}", stderr(&output));" | The requirement says: `The error SHALL NOT show a secret key.` For `--identity "$(cat mu-key.txt)"`, the value starts with `# created:`, so the guard lets it through, and the error of the open prints the value with the secret key (ver-1). Each scenario itself holds and has a test. | 3 |
| A restore refuses a damaged encrypted backup | MET | crates/mu-cli/src/backup_age.rs:267 — "io::ErrorKind::InvalidData \| io::ErrorKind::UnexpectedEof => {"; crates/mu-cli/src/journal_verb.rs:330 — "*refused.lock().unwrap_or_else(PoisonError::into_inner) = Some(error);"; crates/mu-cli/tests/journal_backup.rs:1493 — "sealed.refuses_with_key(&file, DAMAGED).await;"; crates/mu-cli/tests/journal_backup.rs:1501 — "sealed.refuses_with_key(&file, DAMAGED).await;" |  | 3 |

## Coverage matrix

| scenario | covered by | status | verified | added |
|---|---|---|---|---|
| An encrypted backup of an empty journal | crates/mu-cli/tests/journal_backup.rs: an_empty_journal_for_a_recipient | covered | pass | 3 |
| An encrypted backup to a file that exists | crates/mu-cli/tests/journal_backup.rs: a_file_that_exists_asks_for_no_backup_passphrase | covered | pass | 3 |
| A backup for the key of a recipients file | crates/mu-cli/tests/journal_backup.rs: a_backup_for_a_recipients_file | covered | pass | 3 |
| A backup for two keys | crates/mu-cli/tests/journal_backup.rs: a_backup_for_two_recipients | covered | pass | 3 |
| A passphrase on stdin | crates/mu-cli/tests/journal_backup.rs: a_backup_passphrase_on_stdin | covered | pass | 3 |
| A passphrase on a terminal | crates/mu-cli/tests/journal_backup.rs: a_backup_passphrase_on_a_terminal | covered | pass | 3 |
| Two answers that differ | crates/mu-cli/tests/journal_backup.rs: two_backup_passphrases_that_differ | partial | pass | 3 |
| An empty passphrase | crates/mu-cli/tests/journal_backup.rs: an_empty_backup_passphrase | covered | pass | 3 |
| A passphrase and a key | crates/mu-cli/tests/journal_backup.rs: a_backup_passphrase_with_a_key | covered | pass | 3 |
| The file during a backup | crates/mu-cli/src/journal_verb.rs: an_encrypted_backup_writes_only_age_data | covered | pass | 3 |
| An encrypted stream that ends early | crates/mu-cli/src/journal_verb.rs: a_failed_encrypted_stream_leaves_no_file | covered | pass | 3 |
| A secret key in the place of a public key | crates/mu-cli/tests/journal_backup.rs: a_secret_key_as_a_recipient_is_not_shown | covered | pass | 3 |
| A bad line in a recipients file | crates/mu-cli/tests/journal_backup.rs: a_bad_line_in_a_recipients_file | covered | pass | 3 |
| A recipients file that does not exist | crates/mu-cli/tests/journal_backup.rs: a_missing_recipients_file | covered | pass | 3 |
| A secret key in the place of a recipients file | crates/mu-cli/tests/journal_backup.rs: a_secret_key_in_the_place_of_a_file_is_not_shown | covered | pass | 3 |
| A recipients file with no key | crates/mu-cli/tests/journal_backup.rs: a_recipients_file_with_no_key | covered | pass | 3 |
| The text form of age | crates/mu-cli/tests/journal_backup.rs: a_restore_of_the_text_form | covered | pass | 3 |
| An encrypted backup of the version 1 | crates/mu-cli/tests/journal_backup.rs: a_restore_of_an_encrypted_version_1_backup | covered | pass | 3 |
| A changed text inside an encrypted backup | crates/mu-cli/tests/journal_backup.rs: a_changed_text_inside_an_encrypted_backup | covered | pass | 3 |
| A restore with an identity file | crates/mu-cli/tests/journal_backup.rs: a_restore_with_an_identity_file | covered | pass | 3 |
| The second identity file matches | crates/mu-cli/tests/journal_backup.rs: a_restore_with_the_second_identity_file | covered | pass | 3 |
| A secret key from a pipe | crates/mu-cli/tests/journal_backup.rs: a_restore_with_a_secret_key_from_a_pipe | covered | pass | 3 |
| A passphrase for a restore on stdin | crates/mu-cli/tests/journal_backup.rs: a_restore_passphrase_on_stdin | covered | pass | 3 |
| A passphrase for a restore on a terminal | crates/mu-cli/tests/journal_backup.rs: a_restore_passphrase_on_a_terminal | covered | pass | 3 |
| An empty passphrase for a restore | crates/mu-cli/tests/journal_backup.rs: an_empty_restore_passphrase | covered | pass | 3 |
| No server for a passphrase | crates/mu-cli/tests/journal_backup.rs: no_server_asks_for_no_restore_passphrase | covered | pass | 3 |
| No identity | crates/mu-cli/tests/journal_backup.rs: no_identity_is_refused | covered | pass | 3 |
| Another identity | crates/mu-cli/tests/journal_backup.rs: another_identity_is_refused | covered | pass | 3 |
| A wrong passphrase | crates/mu-cli/tests/journal_backup.rs: a_wrong_passphrase_is_refused | covered | pass | 3 |
| An identity for a plain backup | crates/mu-cli/tests/journal_backup.rs: an_identity_for_a_plain_backup_is_refused | covered | pass | 3 |
| An identity for a passphrase backup | crates/mu-cli/tests/journal_backup.rs: an_identity_for_a_passphrase_backup_is_refused | covered | pass | 3 |
| A bad identity file | crates/mu-cli/tests/journal_backup.rs: a_bad_identity_file | covered | pass | 3 |
| An identity file that does not exist | crates/mu-cli/tests/journal_backup.rs: a_missing_identity_file | covered | pass | 3 |
| A secret key in the place of an identity file | crates/mu-cli/tests/journal_backup.rs: a_secret_key_in_the_place_of_a_file_is_not_shown | covered | pass | 3 |
| An identity file with no key | crates/mu-cli/tests/journal_backup.rs: an_identity_file_with_no_key | covered | pass | 3 |
| A changed byte | crates/mu-cli/tests/journal_backup.rs: a_changed_byte_in_an_encrypted_backup | covered | pass | 3 |
| Damage after good lines | crates/mu-cli/tests/journal_backup.rs: damage_after_good_lines | covered | pass | 3 |
| Damage after the last event | crates/mu-cli/tests/journal_backup.rs: damage_after_the_last_event | covered | pass | 3 |
| An encrypted backup that ends early | crates/mu-cli/tests/journal_backup.rs: an_encrypted_backup_that_ends_early | covered | pass | 3 |
| An encrypted backup cut in its header | crates/mu-cli/tests/journal_backup.rs: an_encrypted_backup_cut_in_its_header | covered | pass | 3 |

### Not run

None.

## Verification runs

- exit 0: `cargo info age`
- exit 0: `cargo deny check`
- exit 0: `cargo nextest run -p mu-cli --lib --locked -E 'test(journal_verb)'`
- exit 0: `cargo nextest run -p mu-cli --test journal_backup --locked -E 'test(recipient)'`
- exit 0: `cargo nextest run -p mu-cli --test journal_backup --locked -E 'test(backup_passphrase)'`
- exit 0: `cargo nextest run -p mu-cli --locked -E 'test(backup_age) | binary(journal_backup)'`
- exit 0: `cargo nextest run -p mu-cli --test journal_backup --locked -E 'test(restore_passphrase)'`
- exit 0: `cargo nextest run -p mu-cli --test journal_backup --locked -E 'test(identity) | test(wrong_passphrase) | test(place_of_a_file)'`
- exit 0: `cargo nextest run -p mu-cli --test journal_backup --locked -E 'test(changed_byte) | test(damage) | test(ends_early) | test(cut_in_its_header)'`
- exit 0: `mise run lint:changes`
- exit 0: `mise run check`
- exit 0: `cargo nextest run -p mu-cli --lib --locked -E 'test(=journal_verb::tests::a_failed_encrypted_stream_leaves_no_file)'`
- exit 0: `cargo nextest run -p mu-cli --lib --locked -E 'test(=journal_verb::tests::an_encrypted_backup_writes_only_age_data)'`
- exit 0: `cargo nextest run -p mu-cli --test journal_backup --locked -E 'test(=a_backup_for_a_recipients_file)'`
- exit 0: `cargo nextest run -p mu-cli --test journal_backup --locked -E 'test(=a_backup_for_two_recipients)'`
- exit 0: `cargo nextest run -p mu-cli --test journal_backup --locked -E 'test(=a_backup_passphrase_on_a_terminal)'`
- exit 0: `cargo nextest run -p mu-cli --test journal_backup --locked -E 'test(=a_backup_passphrase_on_stdin)'`
- exit 0: `cargo nextest run -p mu-cli --test journal_backup --locked -E 'test(=a_backup_passphrase_with_a_key)'`
- exit 0: `cargo nextest run -p mu-cli --test journal_backup --locked -E 'test(=a_bad_identity_file)'`
- exit 0: `cargo nextest run -p mu-cli --test journal_backup --locked -E 'test(=a_bad_line_in_a_recipients_file)'`
- exit 0: `cargo nextest run -p mu-cli --test journal_backup --locked -E 'test(=a_changed_byte_in_an_encrypted_backup)'`
- exit 0: `cargo nextest run -p mu-cli --test journal_backup --locked -E 'test(=a_changed_text_inside_an_encrypted_backup)'`
- exit 0: `cargo nextest run -p mu-cli --test journal_backup --locked -E 'test(=a_file_that_exists_asks_for_no_backup_passphrase)'`
- exit 0: `cargo nextest run -p mu-cli --test journal_backup --locked -E 'test(=a_missing_identity_file)'`
- exit 0: `cargo nextest run -p mu-cli --test journal_backup --locked -E 'test(=a_missing_recipients_file)'`
- exit 0: `cargo nextest run -p mu-cli --test journal_backup --locked -E 'test(=a_recipients_file_with_no_key)'`
- exit 0: `cargo nextest run -p mu-cli --test journal_backup --locked -E 'test(=a_restore_of_an_encrypted_version_1_backup)'`
- exit 0: `cargo nextest run -p mu-cli --test journal_backup --locked -E 'test(=a_restore_of_the_text_form)'`
- exit 0: `cargo nextest run -p mu-cli --test journal_backup --locked -E 'test(=a_restore_passphrase_on_a_terminal)'`
- exit 0: `cargo nextest run -p mu-cli --test journal_backup --locked -E 'test(=a_restore_passphrase_on_stdin)'`
- exit 0: `cargo nextest run -p mu-cli --test journal_backup --locked -E 'test(=a_restore_with_a_secret_key_from_a_pipe)'`
- exit 0: `cargo nextest run -p mu-cli --test journal_backup --locked -E 'test(=a_restore_with_an_identity_file)'`
- exit 0: `cargo nextest run -p mu-cli --test journal_backup --locked -E 'test(=a_restore_with_the_second_identity_file)'`
- exit 0: `cargo nextest run -p mu-cli --test journal_backup --locked -E 'test(=a_secret_key_as_a_recipient_is_not_shown)'`
- exit 0: `cargo nextest run -p mu-cli --test journal_backup --locked -E 'test(=a_secret_key_in_the_place_of_a_file_is_not_shown)'`
- exit 0: `cargo nextest run -p mu-cli --test journal_backup --locked -E 'test(=a_wrong_passphrase_is_refused)'`
- exit 0: `cargo nextest run -p mu-cli --test journal_backup --locked -E 'test(=an_empty_backup_passphrase)'`
- exit 0: `cargo nextest run -p mu-cli --test journal_backup --locked -E 'test(=an_empty_journal_for_a_recipient)'`
- exit 0: `cargo nextest run -p mu-cli --test journal_backup --locked -E 'test(=an_empty_restore_passphrase)'`
- exit 0: `cargo nextest run -p mu-cli --test journal_backup --locked -E 'test(=an_encrypted_backup_cut_in_its_header)'`
- exit 0: `cargo nextest run -p mu-cli --test journal_backup --locked -E 'test(=an_encrypted_backup_that_ends_early)'`
- exit 0: `cargo nextest run -p mu-cli --test journal_backup --locked -E 'test(=an_identity_file_with_no_key)'`
- exit 0: `cargo nextest run -p mu-cli --test journal_backup --locked -E 'test(=an_identity_for_a_passphrase_backup_is_refused)'`
- exit 0: `cargo nextest run -p mu-cli --test journal_backup --locked -E 'test(=an_identity_for_a_plain_backup_is_refused)'`
- exit 0: `cargo nextest run -p mu-cli --test journal_backup --locked -E 'test(=another_identity_is_refused)'`
- exit 0: `cargo nextest run -p mu-cli --test journal_backup --locked -E 'test(=damage_after_good_lines)'`
- exit 0: `cargo nextest run -p mu-cli --test journal_backup --locked -E 'test(=damage_after_the_last_event)'`
- exit 0: `cargo nextest run -p mu-cli --test journal_backup --locked -E 'test(=no_identity_is_refused)'`
- exit 0: `cargo nextest run -p mu-cli --test journal_backup --locked -E 'test(=no_server_asks_for_no_restore_passphrase)'`
- exit 0: `cargo nextest run -p mu-cli --test journal_backup --locked -E 'test(=two_backup_passphrases_that_differ)'`

## Dropped

None.

## Lens notes

- verify: D3 says that backup_age.rs is the only file that calls the functions of age. journal_verb.rs calls wrap_output (line 131) and StreamWriter::finish (line 140). D4 puts this writer in journal_verb.rs, so this is loose text in D3 and no drift of the code.
- verify: a_file_that_exists_asks_for_no_backup_passphrase asserts `something is at the path` and not the path that the scenario names. a_file_that_exists_is_kept asserts the path on the same line of code.
- verify: two_answers_that_differ in crates/mu-cli/tests/world_edit.rs proves the check of the two answers in password::ask for `mu world add`. It does not run the backup verb, so ver-2 stays.
- verify: The read checks of tasks 2.4, 3.5 and 3.6 hold at head.

## Ledger

| id | first | last | severity | scope | consequence | location | disposition | basis | fixed_after | override | judge | claim |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| R-1 | 1 | 3 | blocker | in-change | unmet-requirement | ["artifact",["specs/journal-backup/spec.md","Requirement: A restore refuses a damaged encrypted backup"],"IF an encrypted backup is changed or ends early, THEN `mu journal restore` SHALL exit with status 1 and say that the backup is damaged or ends early."] | resolved | resolved in round 3 from fixed 15958b90df261dcaf9dc286429137757428c5e3f | 1 |  | severity? should-fix 0.80 | The requirement promises the damage message for every changed or cut encrypted backup, but D5 and D7 give another message for damage in the age header. A changed byte in the first 19 bytes, or a file cut inside the mark, is read as a plain backup and gives a JSON error on line 1, or 'not encrypted' with --identity. A changed version number gives the unknown format text of the crate. |
| R-2 | 1 | 3 | should-fix | in-change | wrong-behaviour | ["artifact",["design.md","D7: Each failure of the crate gets a text of mu"],"\| `UnknownFormat` and `ExcessiveWork` \| The text of the crate \|"] | resolved | resolved in round 3 from fixed 15958b90df261dcaf9dc286429137757428c5e3f | 1 |  |  | D5 and D7 treat UnknownFormat as a later age version, but the crate also gives it for a version 1 header that does not parse. A damaged backup then tells the player to upgrade, not that it is damaged. |
| R-3 | 1 | 3 | should-fix | deviates-design | wrong-behaviour | ["artifact",["design.md","D10: A restore accepts a passphrase backup of a faster machine"],"So the restore sets the limit to the work factor 22."] | resolved | resolved in round 3 from fixed 15958b90df261dcaf9dc286429137757428c5e3f | 1 |  | scope? in-change 0.68 | A fixed limit of 22 raises the crate's default (target plus 4) only where the target is below 18, and lowers it above 18. The backup cost has no such cap, so a machine with a target above 22 cannot restore its own backup. |
| R-4 | 1 | 3 | blocker | in-change | unmet-requirement | ["artifact",["design.md","Invariants"],"I4: No error shows the text that the user gave as a key."] | fixed | 21ec53baf2106df94b158a3f186501b04066538e | 3 |  | scope? in-change 0.94 | I4 says that no error shows the text that the user gave as a key, but only --recipient is guarded. A user who gives the secret key itself to --identity or --recipients-file in place of a path gets a file error that names the path, which is the secret key. |
| R-5 | 1 | 3 | should-fix | in-change | false-test | ["artifact",["specs/journal-backup/spec.md","Scenario: An encrypted backup that ends early"],"an encrypted backup with its last 20 bytes removed"] | resolved | resolved in round 3 from fixed 15958b90df261dcaf9dc286429137757428c5e3f | 1 |  |  | The planned early-end test cuts 20 bytes from a small backup, which is one age chunk, so the crate reports InvalidData. A backup cut exactly between two 64 KiB chunks reports UnexpectedEof, and no test reaches that half of the D7 row. The test passes when the verb does not map UnexpectedEof. |
| R-6 | 1 | 3 | should-fix | in-change | false-test | ["artifact",["design.md","D7: Each failure of the crate gets a text of mu"],"This holds also for damage after the last event line, because the reader reads to the end of the file."] | resolved | resolved in round 3 from fixed 15958b90df261dcaf9dc286429137757428c5e3f | 1 |  |  | The test of I3 damages the chunk that holds the end of the last event line, so the server never gets event 5. The edge of I3 is damage after the server got every event, which D7 claims to hold. A verb that stops its read at the last event passes the planned test and restores a damaged backup. |
| R-7 | 1 | 3 | should-fix | in-change | unmet-requirement | ["artifact",["specs/journal-backup/spec.md","Requirement: A backup refuses a key that it cannot use"],"or a recipients file cannot be read or holds no key, THEN `mu journal backup` SHALL exit with status 1."] | resolved | resolved in round 3 from fixed 15958b90df261dcaf9dc286429137757428c5e3f | 1 |  |  | The requirement covers a recipients file that cannot be read, but no scenario and no planned test gives a path that does not exist. |
| R-8 | 1 | 3 | should-fix | in-change | unmet-requirement | ["artifact",["specs/journal-backup/spec.md","Requirement: A restore says why it cannot open a backup"],"and an identity file that does not read or holds no key."] | resolved | resolved in round 3 from fixed 15958b90df261dcaf9dc286429137757428c5e3f | 1 |  |  | The requirement names an identity file that does not read as a cause, but the scenarios and planned tests cover only a bad line and a file with no key. None gives a path that does not exist. |
| R-9 | 1 | 3 | suggestion | in-change |  | ["artifact",["design.md","D1: The crate `age` does the encryption"],"Four crates get a second copy in the tree: `nom`, `thiserror`, `thiserror-impl` and `toml`."] | resolved | resolved in round 3 from fixed 15958b90df261dcaf9dc286429137757428c5e3f | 1 |  | severity? should-fix 0.73 | thiserror and thiserror-impl already have two copies in the tree at head, so age does not bring the second copy. A skip reason written from D1 would name the wrong crates. |
| R-10 | 1 | 3 | suggestion | in-change |  | ["artifact",["design.md","Risks / Trade-offs"],"The guide says to keep the key away from the backup, and to try a restore."] | resolved | resolved in round 3 from fixed 15958b90df261dcaf9dc286429137757428c5e3f | 1 |  |  | The mitigation for a lost key says that the guide tells the player to keep the key away from the backup and to try a restore. No task puts either piece of advice in the guide. |
| R-11 | 1 | 3 | suggestion | in-change |  | ["artifact",["design.md","Risks / Trade-offs"],"The guide recommends a key, and a long passphrase where a key does not fit."] | resolved | resolved in round 3 from fixed 15958b90df261dcaf9dc286429137757428c5e3f | 1 |  | severity? should-fix 0.66 | The mitigation for a weak passphrase says that the guide recommends a key, and a long passphrase where a key does not fit. No task asks for this recommendation. |
| R-12 | 1 | 3 | suggestion | in-change |  | ["artifact",["specs/journal-backup/spec.md","Requirement: A restore asks for the passphrase of a backup"],"Otherwise it SHALL read one line of stdin."] | resolved | resolved in round 3 from fixed 15958b90df261dcaf9dc286429137757428c5e3f | 1 |  | severity? should-fix 0.66 | An empty passphrase has a scenario for the backup and none for the restore. The new function ask_once needs its own check of an empty answer on a terminal. |
| R-13 | 1 | 3 | suggestion | in-change |  | ["artifact",["specs/journal-backup/spec.md","Requirement: The plain text of an encrypted backup never reaches the disk"],"IF the backup fails after it starts, THEN the verb SHALL leave no file."] | resolved | resolved in round 3 from fixed 15958b90df261dcaf9dc286429137757428c5e3f | 1 |  |  | A signal such as Ctrl-C during an encrypted backup ends the verb with no cleanup, so the temporary age file stays in the directory. Neither a scenario nor Not covered names this case. |
| R-14 | 1 | 3 | suggestion | in-change |  | ["artifact",["specs/journal-backup/spec.md","Scenario: A passphrase and a key"],"the user runs the verb with `--passphrase` and `--recipients-file <dir>/keys.txt`"] | resolved | resolved in round 3 from fixed 15958b90df261dcaf9dc286429137757428c5e3f | 1 |  | severity? should-fix 0.64 | The usage error for a passphrase with a key has a scenario for --recipients-file only. If the conflict with --recipient is missing, no planned test fails. |
| R-15 | 1 | 3 | suggestion | in-change |  | ["artifact",["design.md","D5: A restore reads the kind of the file from its start"],"So an age file of a later version of the format gives the error of the crate for an unknown format, and not an error about JSON."] | resolved | resolved in round 3 from fixed 15958b90df261dcaf9dc286429137757428c5e3f | 1 |  | severity? should-fix 0.62 | D5 states the result for an age file of a later format version, but no scenario and no planned test gives such a file, and Not covered does not list it. |
| R-16 | 3 | 3 | blocker | in-change | false-test | ["path","crates/mu-cli/tests/journal_backup.rs",1173] | fixed | 21ec53baf2106df94b158a3f186501b04066538e | 3 |  |  | two_backup_passphrases_that_differ still passes when the check of the two answers is removed. The verb then starts a server on none.sock, which inherits MU_JOURNAL_KIND=memory from the test. That server refuses the backup, so the status is also 1 and no file exists. |
| R-17 | 3 | 3 | blocker | in-change | false-test | ["path","crates/mu-cli/tests/journal_backup.rs",1010] | fixed | 21ec53baf2106df94b158a3f186501b04066538e | 3 |  |  | Sealed::refuses drops its server with no wait for the exit, and two tests then start a second server on the same socket. Order that fails: the drop sends SIGKILL, the new server tries the socket lock before the old process is gone, it exits with `a server already serves`, and start() panics. |
| R-18 | 3 | 3 | blocker | in-change | unmet-requirement | ["artifact",["tasks.md","4. Review and the checks of the workspace"],"- [ ] 4.2 Make sure that every check of the workspace passes. Verify with `mise run check`. Covers: none"] | fixed | 7566a51dc8783c3fd01db6d2ac26734a9ede0ccf | 3 |  |  | Task 4.2 is not done. Its command `mise run check` exits 0 in the verification runs of this head, so only the run after the fixes and the tick are missing. |
| R-19 | 3 | 3 | blocker | in-change | unmet-requirement | ["artifact",["review","requirement"],"A backup can be encrypted with a passphrase"] | fixed | 21ec53baf2106df94b158a3f186501b04066538e | 3 |  |  | the requirement 'A backup can be encrypted with a passphrase' is PARTIAL: The code holds. The only test of the scenario `Two answers that differ` passes without the check of the answers, because the server that the verb then starts keeps its journal in memory and refuses the backup with the same status and no file (ver-2). |
| R-20 | 3 | 3 | blocker | in-change | unmet-requirement | ["artifact",["review","requirement"],"A backup refuses a key that it cannot use"] | fixed | 21ec53baf2106df94b158a3f186501b04066538e | 3 |  |  | the requirement 'A backup refuses a key that it cannot use' is PARTIAL: The requirement says: `It SHALL NOT show the text that the user gave as a key.` For `--recipients-file "$(cat mu-key.txt)"`, the value starts with `# created:`, so the guard lets it through, and the error of the read prints the value with the secret key (ver-1). Each scenario itself holds and has a test. |
| R-21 | 3 | 3 | blocker | in-change | unmet-requirement | ["artifact",["review","requirement"],"A restore says why it cannot open a backup"] | fixed | 21ec53baf2106df94b158a3f186501b04066538e | 3 |  |  | the requirement 'A restore says why it cannot open a backup' is PARTIAL: The requirement says: `The error SHALL NOT show a secret key.` For `--identity "$(cat mu-key.txt)"`, the value starts with `# created:`, so the guard lets it through, and the error of the open prints the value with the secret key (ver-1). Each scenario itself holds and has a test. |

## Reviewed files

| path | content | patch |
|---|---|---|
| .changes/unreleased/Added-20261216-105811.375.yaml | 35ea34fd170a18c580975d28e39facfe58c29bb6 | sha256:b878397f64483411f144790cbe92927c2b5de28311697f0ce670ddc8d62d4a20 |
| Cargo.lock | 5b1479c86bacd1a23f9b0ac71251e11d8d766e57 | sha256:12695089871959c43e80b39fdf4cd8ab0ddeffa86944ccd81d759ccf17b81843 |
| Cargo.toml | ab8703fb7bbfd3887215023158c170710d15dbc7 | sha256:76ea6c7984e38a0917be801a0a3fc3060b45a947b8d31592d008d4893467b7f3 |
| crates/mu-cli/Cargo.toml | f23ed2cc2e0ce3a5087ff368d8d1dbda210735cc | sha256:c8d825709fb48986461add035c447895854c06f41fbf2aede340c7ffcfdbc173 |
| crates/mu-cli/src/backup_age.rs | 34cfe7d159365ba521d6074813863fcdb5680154 | sha256:241611d319a607136a74cb451993268d2b50313cb205f533765c87c517313736 |
| crates/mu-cli/src/journal_verb.rs | c830075bf264da3807c3d8506d19f8cabf8e82ea | sha256:ace342cb7ff6b34fa0cb4d7fa7859828d02205d8d4943f49a3cb52d5d9c747b4 |
| crates/mu-cli/src/lib.rs | 46a4314ee5220e65ba39d91a70bdae42ff20fa9b | sha256:f3a402ee6f26915f5d9eb0d0fb6a0154db9feae7b31f8a88f156ca3cdac3952d |
| crates/mu-cli/src/password.rs | 65b2209e852cd6551b3aea6c6dd0c67178c17002 | sha256:83ebd7c05fc78ebf2d955adade6e7aed0b37c27a94627b19b683017cd22dfdbe |
| crates/mu-cli/tests/journal_backup.rs | e1ec126e7534981cc13fac1e4554590a4ee970ac | sha256:4979ef6f18c764e018d1ec7ba45acf918e313451737366e1a96c320e99942477 |
| crates/mu-cli/tests/workspace_boundary.rs | dbb5707833b14fa22e65575ef3bb09e03b8b15ab | sha256:70c88f2857c7eef0bba29162d9c7c431ee0a81454faae958c04f99432d7c40ec |
| deny.toml | 029b901a7e260f88743990eab8e6e533dd686c60 | sha256:6b34a6666c385d1f962944338e18985b4d5ca993c58abd54b835661b1b4a5f3f |
| docs/src/content/docs/contributing/stored-data.md | 758229aaad3fdf83099bcd17b68238d454d84a7d | sha256:bba607ff014348cf806be4a2b794aac255741e81e09435ff7ae3744c8f5ee0d1 |
| docs/src/content/docs/decisions/journal-storage.md | 2d95917263c3333c74592ac88391d58870aeec5e | sha256:627c86e9a7a1d97993633edf064cd0d634c97a719371b36ef0630d05ac42e9d2 |
| docs/src/content/docs/guides/journal-backup.md | 1438d3696061d986aa300a6309deb4009e6d7164 | sha256:117974041dcf2bc3bf8455182105419b1f3477e6b12443fbc79f917732734801 |
| openspec/changes/journal-backup-age/.openspec.yaml | ca578edb834e1bf9f9f9ff9d5b0a63e3f78e2891 |  |
| openspec/changes/journal-backup-age/clarify.md | ce1febc62763fec16e63315a4e8d871aedee41f0 |  |
| openspec/changes/journal-backup-age/design.md | 56f9635511b01e735c941ce785d8f5a0031b7fd3 |  |
| openspec/changes/journal-backup-age/proposal.md | 24e1a912886adcc8857289270b51bca453e82950 |  |
| openspec/changes/journal-backup-age/specs/journal-backup/spec.md | 53add4a18dd3535dce80b650a96bd326277ab427 |  |
| openspec/changes/journal-backup-age/tasks.md | sha256:3107ddfadc142f2184f2d48c8113d33ed85413655efd37b391ea7c1804a1a689 |  |
| openspec/review.json | absent |  |

## Plan review (2026-12-16)

Verdict approve at head 0fafd7f8fcbf3d97c0ed6d292982bea2ce4defab.

### Findings

| id | lens | severity | scope | claim | evidence | action | mark | judge | consequence |
|---|---|---|---|---|---|---|---|---|---|

### Coverage matrix

| scenario | covered by | status | verified | added |
|---|---|---|---|---|

### Not run

Plan phase: no verification runs.
