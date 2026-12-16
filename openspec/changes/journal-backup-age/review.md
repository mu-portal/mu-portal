---
verdict: approve
phase: implementation
reviewed_at: 2026-12-16T16:27:37+00:00
head: f8665dc990bd18dadcd7b20d93a0413864ae5d7d
round: 5
next_id: 23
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
| 1 | plan | pass | 201e3220bfdd077b6638a19faa928db5c9109c2f | bef9b319be800a284718af1cf9678490241c092204c280410508f19f941657c5 | 82e5679d5dda | changes-requested | 15 | 0 | 0 | 0 |  |
| 2 | plan | check | 0fafd7f8fcbf3d97c0ed6d292982bea2ce4defab | 62d7ea15f17358946df4a3be1ca660575a89b756c0b089f65deea59fca89427e | 9cf8f09aab36 | approve | 0 | 0 | 0 | 0 |  |
| 3 | implementation | pass | e6e5e3166bae23cb5f837a00a199756eede66553 | 13eff25219097371c79398fbd22d459ed5fb210827a34c0d01b06ae27412148a | 9cf8f09aab36 | changes-requested | 6 | 0 | 1 | 14 |  |
| 4 | implementation | retry | 9bb30eac4bf9ed2dfdf8ecdfd4d82c92f99764fd | 48648359eff1bc8d5c5935347a5c44269dd799f2567e7e093fc4ba25b0cd6038 | 9cf8f09aab36 | changes-requested | 1 | 0 | 2 | 5 |  |
| 5 | implementation | pass | f8665dc990bd18dadcd7b20d93a0413864ae5d7d | 8f7b242a34bcae9780543c1edb9689d7225d5c3e1c6d8f408b9aab6c9c62fe66 | 495dc82e3534 | approve | 0 | 0 | 0 | 3 |  |

## Judge

judge: 0 questions, 0.000 USD

## Requirements

| requirement | grade | evidence | reason | round |
|---|---|---|---|---|
| mu journal backup writes the journal to a file | MET | crates/mu-cli/src/journal_verb.rs:132 — "None => Ok(Self::Plain(out)),"; crates/mu-cli/src/journal_verb.rs:189 — "writeln!(out, "{}", backup_format::header_line(&header)?).map_err(\|error\| failed(&error))?;"; crates/mu-cli/tests/journal_backup.rs:214 — "format!("{}: 5 events of the journal {id}\\n", file.display())"; crates/mu-cli/tests/journal_backup.rs:251 — "assert_eq!(lines(&file).len(), 1);" |  | 5 |
| An encrypted backup is an age file with the lines of a plain backup | MET | crates/mu-cli/src/journal_verb.rs:131 — "Some(encryptor) => encryptor.wrap_output(out).map(Self::Encrypted),"; crates/mu-cli/src/journal_verb.rs:87 — "Ok(_) => return Err(format!("{shown}: something is at the path")),"; crates/mu-cli/tests/journal_backup.rs:1120 — "(text.lines().count(), header["version"].as_u64()),"; crates/mu-cli/tests/journal_backup.rs:1134 — "assert!(!shown.contains("passphrase for"), "{shown}");" |  | 5 |
| A backup can be encrypted to public keys | MET | crates/mu-cli/src/backup_age.rs:71 — "recipients.extend(recipients_of(path)?);"; crates/mu-cli/src/backup_age.rs:102 — ".filter(\|(_, line)\| !line.is_empty() && !line.starts_with('#'))"; crates/mu-cli/tests/journal_backup.rs:1079 — "same_lines(&decrypted(&file, &sealed.key), &sealed.text());"; crates/mu-cli/tests/journal_backup.rs:1101 — "same_lines(&decrypted(&file, identity), &sealed.text());" |  | 5 |
| A backup can be encrypted with a passphrase | MET | crates/mu-cli/src/backup_age.rs:60 — "let passphrase = password::ask(PASSPHRASE, &file.display().to_string())"; crates/mu-cli/src/password.rs:41 — "if first != again {"; crates/mu-cli/src/backup_age.rs:46 — "#[arg(long, conflicts_with_all = ["recipient", "recipients_file"])]"; crates/mu-cli/tests/journal_backup.rs:1149 — "same_lines(&decrypted(&file, &identity), &sealed.text());"; crates/mu-cli/tests/journal_backup.rs:1163 — "assert!(!shown.contains(PASSPHRASE), "{shown}");"; crates/mu-cli/tests/journal_backup.rs:1177 — "assert!(shown.contains("the two answers differ"), "{shown}");"; crates/mu-cli/tests/journal_backup.rs:1187 — "fails_with(&output, "stdin gave no passphrase");"; crates/mu-cli/tests/journal_backup.rs:1199 — "assert_eq!(output.status.code(), Some(2), "{}", stderr(&output));" |  | 5 |
| The plain text of an encrypted backup never reaches the disk | MET | crates/mu-cli/src/journal_verb.rs:179 — "let mut out = Sink::new(temporary, encryptor).map_err(\|error\| failed(&error))?;"; crates/mu-cli/src/journal_verb.rs:480 — "assert!(bytes.len() >= 512 * 1024, "{} bytes", bytes.len());"; crates/mu-cli/src/journal_verb.rs:481 — "assert!(!bytes.windows(6).any(\|window\| window == b"marker"));"; crates/mu-cli/src/journal_verb.rs:509 — "(error.as_str(), names_in(dir.path()))," |  | 5 |
| A backup refuses a key that it cannot use | MET | crates/mu-cli/src/backup_age.rs:68 — "recipients.push(public_key(key).map_err(\|error\| format!("--recipient: {error}"))?);"; crates/mu-cli/src/backup_age.rs:104 — "public_key(line).map_err(\|error\| format!("{shown}: line {number}: {error}"))"; crates/mu-cli/src/backup_age.rs:134 — "let secret = holds_secret_key(path.as_os_str().as_encoded_bytes());"; crates/mu-cli/tests/journal_backup.rs:1217 — "assert_eq!((file.exists(), socket.exists()), (false, false));"; crates/mu-cli/tests/journal_backup.rs:1226 — "assert!(!stderr(&output).contains(&secret), "{}", stderr(&output));"; crates/mu-cli/tests/journal_backup.rs:1246 — "assert!(!stderr(&output).contains(CLASSIC), "{}", stderr(&output));"; crates/mu-cli/tests/journal_backup.rs:1510 — "assert!(!stderr(&output).contains(key), "{}", stderr(&output));" |  | 5 |
| A restore detects an encrypted backup | MET | crates/mu-cli/src/backup_age.rs:180 — "let encrypted = start.starts_with(BINARY_MARK) \|\| start.starts_with(TEXT_MARK);"; crates/mu-cli/tests/journal_backup.rs:1311 — "let mut out = ArmoredWriter::wrap_output(Vec::new(), Format::AsciiArmor).unwrap();"; crates/mu-cli/tests/journal_backup.rs:1329 — "stdout(&output).contains("5 events restored"),"; crates/mu-cli/tests/journal_backup.rs:1343 — "sealed.refuses_with_key(&file, "line 4").await;" |  | 5 |
| A restore reads the secret key from a file | MET | crates/mu-cli/src/backup_age.rs:217 — "identities.extend(identities_of(path)?);"; crates/mu-cli/src/backup_age.rs:270 — "let identities = IdentityFile::from_buffer(BufReader::new(file))"; crates/mu-cli/tests/journal_backup.rs:1278 — "same_lines(&std::fs::read_to_string(&again).unwrap(), &sealed.text());"; crates/mu-cli/tests/journal_backup.rs:1293 — "sealed.restores(&file, &args, "").await;"; crates/mu-cli/tests/journal_backup.rs:1301 — ".restores(&file, &["--identity", "/dev/stdin"], &secret(&sealed.key))" |  | 5 |
| A restore asks for the passphrase of a backup | MET | crates/mu-cli/src/backup_age.rs:239 — "let passphrase = password::ask_once(PASSPHRASE, &shown.to_string())"; crates/mu-cli/src/journal_verb.rs:258 — "let mut lines = backup.open(file, &identities)?.lines();"; crates/mu-cli/tests/journal_backup.rs:1353 — ".restores(&file, &[], &format!("{PASSPHRASE}\\n"))"; crates/mu-cli/tests/journal_backup.rs:1366 — "assert!(!shown.contains(PASSPHRASE), "{shown}");"; crates/mu-cli/tests/journal_backup.rs:1375 — ".refuses(&file, &[], "", "stdin gave no passphrase")"; crates/mu-cli/tests/journal_backup.rs:1401 — "assert!(!shown.contains("passphrase for"), "{shown}");" |  | 5 |
| A restore says why it cannot open a backup | MET | crates/mu-cli/src/backup_age.rs:222 — "Err(format!("{}: {misfit}", file.display()))"; crates/mu-cli/src/backup_age.rs:255 — "Err(DecryptError::NoMatchingKeys \| DecryptError::DecryptionFailed) => {"; crates/mu-cli/src/backup_age.rs:281 — "return Err(format!("{shown}: the file holds no identity"));"; crates/mu-cli/src/backup_age.rs:143 — ""{option}: the value holds a secret key, and the option takes a file""; crates/mu-cli/tests/journal_backup.rs:1010 — "still_waits(&server).await;"; crates/mu-cli/tests/journal_backup.rs:1421 — ".refuses(&file, &args, "", "no identity opens the backup")"; crates/mu-cli/tests/journal_backup.rs:1430 — "sealed.refuses(&file, &[], "another phrase\\n", text).await;"; crates/mu-cli/tests/journal_backup.rs:1473 — "assert!(!shown.contains("not-a-key"), "{shown}");"; crates/mu-cli/tests/journal_backup.rs:1510 — "assert!(!stderr(&output).contains(key), "{}", stderr(&output));" |  | 5 |
| A restore refuses a damaged encrypted backup | MET | crates/mu-cli/src/backup_age.rs:301 — "if is_damage(&error) {"; crates/mu-cli/src/backup_age.rs:192 — "_ => DAMAGED.to_owned(),"; crates/mu-cli/src/journal_verb.rs:330 — "*refused.lock().unwrap_or_else(PoisonError::into_inner) = Some(error);"; crates/mu-server/src/backup.rs:238 — "None => return Err(bad(line, "the line holds no event".to_owned())),"; crates/mu-cli/tests/journal_backup.rs:1010 — "still_waits(&server).await;"; crates/mu-cli/tests/journal_backup.rs:1537 — "sealed.refuses_with_key(&file, DAMAGED).await;"; crates/mu-cli/tests/journal_backup.rs:1557 — "sealed.refuses_with_key(&file, DAMAGED).await;"; crates/mu-cli/tests/journal_backup.rs:1564 — "let file = sealed.seal(&text, \|bytes\| bytes.push(0));"; crates/mu-cli/tests/journal_backup.rs:1576 — "let file = sealed.seal(&text, \|bytes\| bytes.truncate(bytes.len() - 1016));"; crates/mu-cli/tests/journal_backup.rs:1583 — "let file = sealed.seal(&sealed.text(), \|bytes\| bytes.truncate(100));" |  | 5 |

## Coverage matrix

| scenario | covered by | status | verified | added |
|---|---|---|---|---|
| A backup of five events | crates/mu-cli/tests/journal_backup.rs: a_backup_of_five_events | covered | pass | 5 |
| An empty journal | crates/mu-cli/tests/journal_backup.rs: a_backup_of_an_empty_journal | covered | pass | 5 |
| An encrypted backup of an empty journal | crates/mu-cli/tests/journal_backup.rs: an_empty_journal_for_a_recipient | covered | pass | 5 |
| An encrypted backup to a file that exists | crates/mu-cli/tests/journal_backup.rs: a_file_that_exists_asks_for_no_backup_passphrase | covered | pass | 5 |
| A backup for the key of a recipients file | crates/mu-cli/tests/journal_backup.rs: a_backup_for_a_recipients_file | covered | pass | 5 |
| A backup for two keys | crates/mu-cli/tests/journal_backup.rs: a_backup_for_two_recipients | covered | pass | 5 |
| A passphrase on stdin | crates/mu-cli/tests/journal_backup.rs: a_backup_passphrase_on_stdin | covered | pass | 5 |
| A passphrase on a terminal | crates/mu-cli/tests/journal_backup.rs: a_backup_passphrase_on_a_terminal | covered | pass | 5 |
| Two answers that differ | crates/mu-cli/tests/journal_backup.rs: two_backup_passphrases_that_differ | covered | pass | 5 |
| An empty passphrase | crates/mu-cli/tests/journal_backup.rs: an_empty_backup_passphrase | covered | pass | 5 |
| A passphrase and a key | crates/mu-cli/tests/journal_backup.rs: a_backup_passphrase_with_a_key | covered | pass | 5 |
| The file during a backup | crates/mu-cli/src/journal_verb.rs: an_encrypted_backup_writes_only_age_data | covered | pass | 5 |
| An encrypted stream that ends early | crates/mu-cli/src/journal_verb.rs: a_failed_encrypted_stream_leaves_no_file | covered | pass | 5 |
| A secret key in the place of a public key | crates/mu-cli/tests/journal_backup.rs: a_secret_key_as_a_recipient_is_not_shown | covered | pass | 5 |
| A bad line in a recipients file | crates/mu-cli/tests/journal_backup.rs: a_bad_line_in_a_recipients_file | covered | pass | 5 |
| A recipients file that does not exist | crates/mu-cli/tests/journal_backup.rs: a_missing_recipients_file | covered | pass | 5 |
| A secret key in the place of a recipients file | crates/mu-cli/tests/journal_backup.rs: a_secret_key_in_the_place_of_a_file_is_not_shown | covered | pass | 5 |
| A recipients file with no key | crates/mu-cli/tests/journal_backup.rs: a_recipients_file_with_no_key | covered | pass | 5 |
| The text form of age | crates/mu-cli/tests/journal_backup.rs: a_restore_of_the_text_form | covered | pass | 5 |
| An encrypted backup of the version 1 | crates/mu-cli/tests/journal_backup.rs: a_restore_of_an_encrypted_version_1_backup | covered | pass | 5 |
| A changed text inside an encrypted backup | crates/mu-cli/tests/journal_backup.rs: a_changed_text_inside_an_encrypted_backup | covered | pass | 5 |
| A restore with an identity file | crates/mu-cli/tests/journal_backup.rs: a_restore_with_an_identity_file | covered | pass | 5 |
| The second identity file matches | crates/mu-cli/tests/journal_backup.rs: a_restore_with_the_second_identity_file | covered | pass | 5 |
| A secret key from a pipe | crates/mu-cli/tests/journal_backup.rs: a_restore_with_a_secret_key_from_a_pipe | covered | pass | 5 |
| A passphrase for a restore on stdin | crates/mu-cli/tests/journal_backup.rs: a_restore_passphrase_on_stdin | covered | pass | 5 |
| A passphrase for a restore on a terminal | crates/mu-cli/tests/journal_backup.rs: a_restore_passphrase_on_a_terminal | covered | pass | 5 |
| An empty passphrase for a restore | crates/mu-cli/tests/journal_backup.rs: an_empty_restore_passphrase | covered | pass | 5 |
| No server for a passphrase | crates/mu-cli/tests/journal_backup.rs: no_server_asks_for_no_restore_passphrase | covered | pass | 5 |
| No identity | crates/mu-cli/tests/journal_backup.rs: no_identity_is_refused | covered | pass | 5 |
| Another identity | crates/mu-cli/tests/journal_backup.rs: another_identity_is_refused | covered | pass | 5 |
| A wrong passphrase | crates/mu-cli/tests/journal_backup.rs: a_wrong_passphrase_is_refused | covered | pass | 5 |
| An identity for a plain backup | crates/mu-cli/tests/journal_backup.rs: an_identity_for_a_plain_backup_is_refused | covered | pass | 5 |
| An identity for a passphrase backup | crates/mu-cli/tests/journal_backup.rs: an_identity_for_a_passphrase_backup_is_refused | covered | pass | 5 |
| A bad identity file | crates/mu-cli/tests/journal_backup.rs: a_bad_identity_file | covered | pass | 5 |
| An identity file that does not exist | crates/mu-cli/tests/journal_backup.rs: a_missing_identity_file | covered | pass | 5 |
| A secret key in the place of an identity file | crates/mu-cli/tests/journal_backup.rs: a_secret_key_in_the_place_of_a_file_is_not_shown | covered | pass | 5 |
| An identity file with no key | crates/mu-cli/tests/journal_backup.rs: an_identity_file_with_no_key | covered | pass | 5 |
| A changed byte | crates/mu-cli/tests/journal_backup.rs: a_changed_byte_in_an_encrypted_backup | covered | pass | 5 |
| Damage after good lines | crates/mu-cli/tests/journal_backup.rs: damage_after_good_lines | covered | pass | 5 |
| Damage after the last event | crates/mu-cli/tests/journal_backup.rs: damage_after_the_last_event | covered | pass | 5 |
| An encrypted backup that ends early | crates/mu-cli/tests/journal_backup.rs: an_encrypted_backup_that_ends_early | covered | pass | 5 |
| An encrypted backup cut in its header | crates/mu-cli/tests/journal_backup.rs: an_encrypted_backup_cut_in_its_header | covered | pass | 5 |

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
- exit 0: `cargo nextest run -p mu-cli --test journal_backup --locked -E 'test(identity) | test(wrong_passphrase) | test(passphrase_cost) | test(place_of_a_file)'`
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
- exit 0: `cargo nextest run -p mu-cli --test journal_backup --locked -E 'test(=a_backup_of_an_empty_journal)'`
- exit 0: `cargo nextest run -p mu-cli --test journal_backup --locked -E 'test(=a_backup_of_five_events)'`

## Dropped

None.

## Lens notes

- verify: The fixed rows R-20, R-21 and R-22 are gone at head: the guard finds a key at any place of the value, and a file name with only the start of a key opens and is named in its errors. Tests: a_secret_key_in_the_place_of_a_file_is_not_shown and an_identity_file_with_the_name_of_a_secret_key.
- verify: The read checks of the tasks 2.4, 3.5 and 3.6 hold in the three documents.
- verify: The task 4.1 is open. Its only step is this review.
- verify: a_file_that_exists_asks_for_no_backup_passphrase does not check that the terminal shows the path of the file, which its scenario names. a_file_that_exists_is_kept checks the path on the same line of code, so a lost path still fails a test.
- verify: D3 says that backup_age.rs is the only file of src that calls the functions of age. Sink::new in journal_verb.rs calls wrap_output, as the writer of D4 needs, and the unit tests there make a key. This has no effect on behavior.
- verify: unlisted-edge: an age file in the text form with an empty line or spaces before its first line is read as a plain backup, because the mark must be the first bytes.
- verify: unlisted-edge: a line of a recipients file with a space at its end is refused as an incomplete key.
- verify: Task 4.1 is open. Its only step is this review, so it is no open-task finding.
- verify: The read checks of tasks.md belong to batch 1 and are not judged here.

## Ledger

| id | first | last | severity | scope | consequence | location | disposition | basis | fixed_after | override | judge | claim |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| R-1 | 1 | 3 | blocker | in-change | unmet-requirement | ["artifact",["specs/journal-backup/spec.md","Requirement: A restore refuses a damaged encrypted backup"],"IF an encrypted backup is changed or ends early, THEN `mu journal restore` SHALL exit with status 1 and say that the backup is damaged or ends early."] | resolved | resolved in round 3 from fixed 15958b90df261dcaf9dc286429137757428c5e3f | 1 |  | severity? should-fix 0.80 | The requirement promises the damage message for every changed or cut encrypted backup, but D5 and D7 give another message for damage in the age header. A changed byte in the first 19 bytes, or a file cut inside the mark, is read as a plain backup and gives a JSON error on line 1, or 'not encrypted' with --identity. A changed version number gives the unknown format text of the crate. |
| R-2 | 1 | 3 | should-fix | in-change | wrong-behaviour | ["artifact",["design.md","D7: Each failure of the crate gets a text of mu"],"\| `UnknownFormat` and `ExcessiveWork` \| The text of the crate \|"] | resolved | resolved in round 3 from fixed 15958b90df261dcaf9dc286429137757428c5e3f | 1 |  |  | D5 and D7 treat UnknownFormat as a later age version, but the crate also gives it for a version 1 header that does not parse. A damaged backup then tells the player to upgrade, not that it is damaged. |
| R-3 | 1 | 3 | should-fix | deviates-design | wrong-behaviour | ["artifact",["design.md","D10: A restore accepts a passphrase backup of a faster machine"],"So the restore sets the limit to the work factor 22."] | resolved | resolved in round 3 from fixed 15958b90df261dcaf9dc286429137757428c5e3f | 1 |  | scope? in-change 0.68 | A fixed limit of 22 raises the crate's default (target plus 4) only where the target is below 18, and lowers it above 18. The backup cost has no such cap, so a machine with a target above 22 cannot restore its own backup. |
| R-4 | 1 | 4 | blocker | in-change | unmet-requirement | ["artifact",["design.md","Invariants"],"I4: No error shows the text that the user gave as a key."] | resolved | resolved in round 4 from fixed 21ec53baf2106df94b158a3f186501b04066538e | 3 |  | scope? in-change 0.94 | I4 says that no error shows the text that the user gave as a key, but only --recipient is guarded. A user who gives the secret key itself to --identity or --recipients-file in place of a path gets a file error that names the path, which is the secret key. |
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
| R-16 | 3 | 4 | blocker | in-change | false-test | ["path","crates/mu-cli/tests/journal_backup.rs",1173] | resolved | resolved in round 4 from fixed 21ec53baf2106df94b158a3f186501b04066538e | 3 |  |  | two_backup_passphrases_that_differ still passes when the check of the two answers is removed. The verb then starts a server on none.sock, which inherits MU_JOURNAL_KIND=memory from the test. That server refuses the backup, so the status is also 1 and no file exists. |
| R-17 | 3 | 4 | blocker | in-change | false-test | ["path","crates/mu-cli/tests/journal_backup.rs",1010] | resolved | resolved in round 4 from fixed 21ec53baf2106df94b158a3f186501b04066538e | 3 |  |  | Sealed::refuses drops its server with no wait for the exit, and two tests then start a second server on the same socket. Order that fails: the drop sends SIGKILL, the new server tries the socket lock before the old process is gone, it exits with `a server already serves`, and start() panics. |
| R-18 | 3 | 4 | blocker | in-change | unmet-requirement | ["artifact",["tasks.md","4. Review and the checks of the workspace"],"- [ ] 4.2 Make sure that every check of the workspace passes. Verify with `mise run check`. Covers: none"] | resolved | resolved in round 4 from fixed 7566a51dc8783c3fd01db6d2ac26734a9ede0ccf | 3 |  |  | Task 4.2 is not done. Its command `mise run check` exits 0 in the verification runs of this head, so only the run after the fixes and the tick are missing. |
| R-19 | 3 | 4 | blocker | in-change | unmet-requirement | ["artifact",["review","requirement"],"A backup can be encrypted with a passphrase"] | resolved | resolved in round 4 from fixed 21ec53baf2106df94b158a3f186501b04066538e | 3 |  |  | the requirement 'A backup can be encrypted with a passphrase' is PARTIAL: The code holds. The only test of the scenario `Two answers that differ` passes without the check of the answers, because the server that the verb then starts keeps its journal in memory and refuses the backup with the same status and no file (ver-2). |
| R-20 | 3 | 5 | blocker | in-change | unmet-requirement | ["artifact",["review","requirement"],"A backup refuses a key that it cannot use"] | resolved | resolved in round 5 from fixed 80cddac013c2e06d79138ebec89f64af464b8335 | 4 |  |  | the requirement 'A backup refuses a key that it cannot use' is PARTIAL: The requirement says: `It SHALL NOT show the text that the user gave as a key.` For `--recipients-file "$(cat mu-key.txt)"`, the value starts with `# created:`, so the guard lets it through, and the error of the read prints the value with the secret key (ver-1). Each scenario itself holds and has a test. |
| R-21 | 3 | 5 | blocker | in-change | unmet-requirement | ["artifact",["review","requirement"],"A restore says why it cannot open a backup"] | resolved | resolved in round 5 from fixed 80cddac013c2e06d79138ebec89f64af464b8335 | 4 |  |  | the requirement 'A restore says why it cannot open a backup' is PARTIAL: The requirement says: `The error SHALL NOT show a secret key.` For `--identity "$(cat mu-key.txt)"`, the value starts with `# created:`, so the guard lets it through, and the error of the open prints the value with the secret key (ver-1). Each scenario itself holds and has a test. |
| R-22 | 4 | 5 | blocker | deviates-design | unmet-requirement | ["path","crates/mu-cli/src/backup_age.rs",114] | resolved | resolved in round 5 from fixed 80cddac013c2e06d79138ebec89f64af464b8335 | 4 |  | scope? in-change 0.82; severity? should-fix 0.81 | The new guard takes a key file whose name holds `age-secret-key-` for a secret key. If `<dir>/age-secret-key-mu.txt` does not exist, the error says that the value holds a secret key, which is false, and does not name the file. If such a file has a bad line, the error names the line and not the file. Both requirements ask for the name of the file, and `## Not covered` does not list this input. |

## Reviewed files

| path | content | patch |
|---|---|---|
| .changes/unreleased/Added-20261216-105811.375.yaml | 35ea34fd170a18c580975d28e39facfe58c29bb6 | sha256:b878397f64483411f144790cbe92927c2b5de28311697f0ce670ddc8d62d4a20 |
| Cargo.lock | 5b1479c86bacd1a23f9b0ac71251e11d8d766e57 | sha256:12695089871959c43e80b39fdf4cd8ab0ddeffa86944ccd81d759ccf17b81843 |
| Cargo.toml | ab8703fb7bbfd3887215023158c170710d15dbc7 | sha256:76ea6c7984e38a0917be801a0a3fc3060b45a947b8d31592d008d4893467b7f3 |
| crates/mu-cli/Cargo.toml | f23ed2cc2e0ce3a5087ff368d8d1dbda210735cc | sha256:c8d825709fb48986461add035c447895854c06f41fbf2aede340c7ffcfdbc173 |
| crates/mu-cli/src/backup_age.rs | a6e6db5225f4219537295089a93a48739de93d10 | sha256:893c2814b5d31cb5d55c5c2c682316979998100653894886a85c3570efaeb7c1 |
| crates/mu-cli/src/journal_verb.rs | c830075bf264da3807c3d8506d19f8cabf8e82ea | sha256:ace342cb7ff6b34fa0cb4d7fa7859828d02205d8d4943f49a3cb52d5d9c747b4 |
| crates/mu-cli/src/lib.rs | 46a4314ee5220e65ba39d91a70bdae42ff20fa9b | sha256:f3a402ee6f26915f5d9eb0d0fb6a0154db9feae7b31f8a88f156ca3cdac3952d |
| crates/mu-cli/src/password.rs | 26358cec6719876488bed7fd1534cb7e54709e94 | sha256:ae44a1df4bd0b82799575429b47c844268f997285257cc56f14eb2f1885d999c |
| crates/mu-cli/tests/journal_backup.rs | b8461952ff6c8af58e3cdc65ac4a48c33fc7d507 | sha256:26210bcd0619a090fb22bee57bcd911fc15789b2d93158d6a72db24d961ca007 |
| crates/mu-cli/tests/workspace_boundary.rs | dbb5707833b14fa22e65575ef3bb09e03b8b15ab | sha256:70c88f2857c7eef0bba29162d9c7c431ee0a81454faae958c04f99432d7c40ec |
| deny.toml | c7f759922b5b897ccb6744893427989afbbe5628 | sha256:bbffcf40ea67c3db742a9843a2bd5236aa329eee36ef509c6c48c54d216d0885 |
| docs/src/content/docs/contributing/stored-data.md | 758229aaad3fdf83099bcd17b68238d454d84a7d | sha256:bba607ff014348cf806be4a2b794aac255741e81e09435ff7ae3744c8f5ee0d1 |
| docs/src/content/docs/decisions/journal-storage.md | 901ee125eafa38e2ded92ad6d86b1f49cafe4547 | sha256:78f95bdd7276b2abfea93ead8d330a028beb8a4ff1c242e0ac8e9d48ae137f50 |
| docs/src/content/docs/guides/journal-backup.md | 498e39f5d0006326cce1ae716152963078c24b60 | sha256:48049fc89e8e5b699f1b203084314ac6a70c6eb166918dbe12f9c6aa4f8138fe |
| openspec/changes/journal-backup-age/.openspec.yaml | ca578edb834e1bf9f9f9ff9d5b0a63e3f78e2891 |  |
| openspec/changes/journal-backup-age/clarify.md | ce1febc62763fec16e63315a4e8d871aedee41f0 |  |
| openspec/changes/journal-backup-age/design.md | aa15e846302545343635ba912de35c55b7f052fa |  |
| openspec/changes/journal-backup-age/proposal.md | 24e1a912886adcc8857289270b51bca453e82950 |  |
| openspec/changes/journal-backup-age/specs/journal-backup/spec.md | 76fa85a8ea5dc03ba2a01a4242dae17b634f5551 |  |
| openspec/changes/journal-backup-age/tasks.md | sha256:670917a5346f137136a37c8505796ce1270123eb61ce38e34bafbec8803eaade |  |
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
