---
verdict: approve
phase: implementation
reviewed_at: 2026-12-29T16:45:16+00:00
head: 00f3bf74ecef58699697b1570de843fd1af5218e
round: 5
next_id: 16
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
| 1 | plan | pass | cd56d9f6264d0ae857deb1f0a5000bbd3ab32c4d | 5245169e7a4c596228fa1baecd097dca58e4b4b7ceffacbb52294bcc6544b079 | 1cb035a05ca9 | changes-requested | 13 | 0 | 0 | 0 |  |
| 2 | plan | check | a97cd767ba38af3d801d58ce2f005f0173903f37 | c6b17c04801289dabb47b996db00765f2ea900a7a63b2e8afc61d079e7b9cb41 | 815b9ec6ed91 | approve | 0 | 0 | 0 | 0 |  |
| 3 | implementation | pass | 19ff80cefc2edead6a6733b70dd1799808096f2c | 823cbf282b83fc60de362d9dd11b07843bc933370fb828bc6b9fbc2a62e447b0 | d3c616657ed3 | changes-requested | 2 | 0 | 0 | 13 |  |
| 4 | implementation | retry | f151c4faffa8718214f25c0e45c1be9f42522ff1 | 823cbf282b83fc60de362d9dd11b07843bc933370fb828bc6b9fbc2a62e447b0 | d3c616657ed3 | approve | 0 | 0 | 0 | 2 |  |
| 5 | implementation | pass | 00f3bf74ecef58699697b1570de843fd1af5218e | 44a459511c68f16329f4efae3aea57d2a274bc3de759cebe9b151c403968e1dc | 0a90ff37cee2 | approve | 0 | 0 | 0 | 0 |  |

## Judge

judge: 0 questions, 0.000 USD

## Requirements

| requirement | grade | evidence | reason | round |
|---|---|---|---|---|
| A revoke leaves no copy of the device file | MET | crates/mu-server/src/devices/registry.rs:236 — "let copies = file.delete_copies();"; crates/mu-identity/src/private_file.rs:466 — "pub fn delete_copies(path: &Path, application_id: i32) -> Result<(), CopiesStay> {"; crates/mu-server/src/devices/api.rs:128 — "Revoked::CopiesStay(copies) => Err(ConnectError::failed_precondition(format!("; crates/mu-cli/tests/pairing.rs:570 — "assert_eq!(copies.map(\|copy\| copy.exists()), [false, false]);"; crates/mu-cli/tests/pairing.rs:582 — "assert_eq!([text, old].map(\|file\| file.exists()), [true, true]);"; crates/mu-cli/tests/pairing.rs:601 — "fails_naming(&output, &["laptop", "is revoked", copy]);"; crates/mu-cli/tests/pairing.rs:620 — "fails_naming(&output, &["j.db.devices: ", "no removal"]);"; crates/mu-identity/src/private_file.rs:881 — "assert!(error.contains("keys.db.format-1.3:"), "{error}");" |  | 5 |
| mu device revoke removes a device | MET | crates/mu-server/src/devices/registry.rs:238 — "file.remove(&device.key.hash())?;"; crates/mu-server/src/devices/api.rs:125 — "Revoked::Unknown => Err(ConnectError::not_found(format!("; crates/mu-cli/src/device_verb.rs:104 — "Ok(format!("{name}: revoked\\n"))"; crates/mu-cli/tests/pairing.rs:538 — "assert_eq!(stdout(&output), "laptop: revoked\\n");"; crates/mu-cli/tests/pairing.rs:542 — "fails_naming(&device.mu(&show).await, &["mu pair", "mu join"]);"; crates/mu-cli/tests/pairing.rs:549 — "fails_naming(&output, &["tablet"]);" |  | 5 |
| The server copies a presence file before it moves it | MET | crates/mu-identity/src/private_file.rs:330 — "keep_copy(&conn, path, format)?;"; crates/mu-identity/src/private_file.rs:410 — "if copies.any(\|copy\| is_the_copy(&copy.path, part, path)) {"; crates/mu-identity/src/private_file.rs:418 — "Err(error) if error.kind() == io::ErrorKind::NotFound => break copy,"; crates/mu-server/tests/presence.rs:852 — "assert_eq!(hosts_of_format_1(&copy), ["attic", "desk"]);"; crates/mu-server/tests/presence.rs:884 — "assert_eq!(fs::read(copy_of(&home)).unwrap(), before);"; crates/mu-server/tests/presence.rs:906 — "assert_eq!(hosts_of_format_1(&new), ["desk"]);"; crates/mu-server/tests/presence.rs:921 — "["journal.db.presence", "journal.db.presence.format-1"]"; crates/mu-server/tests/presence.rs:934 — "assert!(copy_of(&home).is_dir());"; crates/mu-server/tests/presence.rs:949 — "matches!(warnings[..], [warning] if warning.contains(&copy)),"; crates/mu-server/tests/presence.rs:1275 — "assert_eq!(presence_names(&home), ["journal.db.presence"]);" |  | 5 |
| One open at a time moves a presence file | MET | crates/mu-identity/src/private_file.rs:318 — "lock(&conn).map_err(sqlite)?;"; crates/mu-identity/src/private_file.rs:320 — "let format = format_of(&conn)?;"; crates/mu-identity/src/private_file.rs:353 — "conn.execute_batch("BEGIN EXCLUSIVE")?;"; crates/mu-server/src/presence/store.rs:422 — "assert_eq!(file.load().unwrap().records.len(), 2);"; crates/mu-server/src/presence/store.rs:429 — "assert_eq!(copies, [dir.path().join("j.presence.format-1")]);"; crates/mu-identity/src/private_file.rs:707 — "assert_eq!(format_and_row(&dir.path().join("keys.db.format-1")), (1, 7));" |  | 5 |
| A removed record leaves no copy | MET | crates/mu-server/src/presence.rs:404 — "inner.mark_removal();"; crates/mu-server/src/presence.rs:381 — "inner.mark_removal();"; crates/mu-server/src/presence.rs:493 — "self.lock().mark_removal();"; crates/mu-server/src/presence/store.rs:162 — "let copies = if changes.removal {"; crates/mu-identity/src/private_file.rs:476 — "let is_ours = copy.is_part"; crates/mu-server/tests/presence.rs:1007 — "assert_eq!(presence_names(&home), ["journal.db.presence"]);"; crates/mu-server/tests/presence.rs:1050 — "assert_eq!(presence_names(&home), ["journal.db.presence"]);"; crates/mu-server/tests/presence.rs:1111 — "assert_eq!(presence_names(&home), ["journal.db.presence"]);"; crates/mu-server/tests/presence.rs:1127 — "assert_eq!(presence_names(&home), before);"; crates/mu-server/tests/presence.rs:1147 — "matches!(warnings[..], [warning] if warning.contains(&copy)),"; crates/mu-server/tests/presence.rs:1168 — "assert_eq!(presence_names(&home), ["journal.db.presence"]);"; crates/mu-server/tests/presence.rs:1202 — "assert_eq!(log.text().matches(NO_WRITE).count(), 1, "{}", log.text());"; crates/mu-server/tests/presence.rs:1221 — "assert_eq!(log.text().matches(COPY_STAYS).count(), 1, "{}", log.text());"; crates/mu-server/tests/presence.rs:1260 — "assert_eq!(fs::read(copy_of(&home)).unwrap(), before);" |  | 5 |
| A revoke that stops early can run again | MET | crates/mu-server/src/devices/registry.rs:237 — "before();"; crates/mu-server/src/devices/registry.rs:238 — "file.remove(&device.key.hash())?;"; crates/mu-server/src/devices/api.rs:157 — "let before = \|\| presence.delete_copies();"; crates/mu-server/tests/presence.rs:1074 — "assert!(failed.is_err());"; crates/mu-server/tests/presence.rs:1076 — "assert!(!copy_of(&home).exists());"; crates/mu-server/tests/presence.rs:1078 — "revoke_laptop(&server).await;" |  | 5 |
| A start keeps the copies of the presence file | MET | crates/mu-server/src/presence.rs:277 — "inner.remove(&key);"; crates/mu-server/src/presence/store.rs:165 — "Ok(())"; crates/mu-server/tests/presence.rs:1091 — "assert_eq!(stored(&home, paired), Some(0));"; crates/mu-server/tests/presence.rs:1096 — "assert_eq!(held, 1);" |  | 5 |
| A presence file that the server cannot use keeps its copies | MET | crates/mu-server/src/presence.rs:259 — "presence.lock().unusable = Some(path);"; crates/mu-server/src/presence.rs:369 — "if let Some(path) = &self.file {"; crates/mu-server/src/presence.rs:594 — "} else if let Some(path) = &self.unusable {"; crates/mu-server/tests/presence.rs:1238 — "assert_eq!(fs::read(copy_of(&home)).unwrap(), before);"; crates/mu-server/tests/presence.rs:1245 — "assert_eq!(warnings, 1, "{log}");" |  | 5 |

## Coverage matrix

| scenario | covered by | status | verified | added |
|---|---|---|---|---|
| Two copies | crates/mu-cli/tests/pairing.rs: a_revoke_deletes_two_copies | covered | pass | 5 |
| A device file of another name | crates/mu-cli/tests/pairing.rs: a_revoke_keeps_other_files | covered | pass | 5 |
| A copy that stays | crates/mu-cli/tests/pairing.rs: a_revoke_with_a_copy_that_stays | covered | pass | 5 |
| A revoke that fails | crates/mu-cli/tests/pairing.rs: a_failed_revoke_does_not_say_revoked | covered | pass | 5 |
| A revoked device | crates/mu-cli/tests/pairing.rs: a_revoked_device_cannot_connect | covered | pass | 5 |
| An unknown device | crates/mu-cli/tests/pairing.rs: a_revoke_of_an_unknown_device | covered | pass | 5 |
| The copy of the format 1 | crates/mu-server/tests/presence.rs: the_copy_of_the_format_1 | covered | pass | 5 |
| A copy from an earlier start | crates/mu-server/tests/presence.rs: a_copy_from_an_earlier_start | covered | pass | 5 |
| Two copies from earlier starts | crates/mu-server/tests/presence.rs: two_copies_from_earlier_starts | covered | pass | 5 |
| A copy with the same data | crates/mu-server/tests/presence.rs: a_copy_with_the_same_data | covered | pass | 5 |
| Another thing at the path of the copy | crates/mu-server/tests/presence.rs: another_thing_at_the_path_of_the_copy | covered | pass | 5 |
| A path that the server cannot write | crates/mu-server/tests/presence.rs: a_path_that_the_server_cannot_write | covered | pass | 5 |
| A file of the current format | crates/mu-server/tests/presence.rs: a_file_of_the_current_format | covered | pass | 5 |
| Four opens at one time | crates/mu-server/src/presence/store.rs: four_opens_of_the_format_1 | covered | pass | 5 |
| A forget | crates/mu-server/tests/presence.rs: a_forget_deletes_the_copies | covered | pass | 5 |
| A revoke | crates/mu-server/tests/presence.rs: a_revoke_deletes_the_copies | covered | pass | 5 |
| A file that is no copy | crates/mu-server/tests/presence.rs: a_file_that_is_no_copy_stays | covered | pass | 5 |
| A copy that the server cannot delete | crates/mu-server/tests/presence.rs: a_copy_that_the_server_cannot_delete | covered | pass | 5 |
| A second try | crates/mu-server/tests/presence.rs: a_deletion_runs_again_after_a_new_report | covered | pass | 5 |
| A write that fails after a copy that stays | crates/mu-server/tests/presence.rs: a_failed_write_after_a_copy_that_stays | covered | pass | 5 |
| A copy that stays after a write that failed | crates/mu-server/tests/presence.rs: a_copy_that_stays_after_a_failed_write | covered | pass | 5 |
| A write that removes no record | crates/mu-server/tests/presence.rs: a_write_with_no_removed_record_keeps_the_copies | covered | pass | 5 |
| A revoke of a device with no record | crates/mu-server/tests/presence.rs: a_revoke_with_no_record_deletes_the_copies | covered | pass | 5 |
| A device file that the server cannot write | crates/mu-server/tests/presence.rs: a_revoke_that_fails_can_run_again | covered | pass | 5 |
| A record of a device that is not paired | crates/mu-server/tests/presence.rs: a_start_that_removes_a_record_keeps_the_copies | covered | pass | 5 |
| A revoke with a damaged file | crates/mu-server/tests/presence.rs: a_revoke_with_a_presence_file_that_the_server_cannot_use | covered | pass | 5 |

### Not run

None.

## Verification runs

- exit 0: `mise run docs:check` (round 5)
- exit 0: `mise run lint:changes` (round 5)
- exit 0: `mise run lint:specs` (round 5)
- exit 0: `cargo nextest run -p mu-cli --test journal_migration --locked` (round 5)
- exit 0: `cargo nextest run -p mu-cli --test pairing --locked` (round 5)
- exit 0: `cargo nextest run -p mu-config --lib --locked` (round 5)
- exit 0: `cargo nextest run -p mu-identity --lib --locked` (round 5)
- exit 0: `cargo nextest run -p mu-identity -p mu-server --lib --locked -E 'test(four_opens)'` (round 5)
- exit 0: `cargo nextest run -p mu-server --test presence --locked` (round 5)
- exit 0: `mise run check` (round 5)
- exit 0: `cargo nextest run -p mu-cli --test pairing --locked -E 'test(=a_failed_revoke_does_not_say_revoked)'` (round 5)
- exit 0: `cargo nextest run -p mu-cli --test pairing --locked -E 'test(=a_revoke_deletes_two_copies)'` (round 5)
- exit 0: `cargo nextest run -p mu-cli --test pairing --locked -E 'test(=a_revoke_keeps_other_files)'` (round 5)
- exit 0: `cargo nextest run -p mu-cli --test pairing --locked -E 'test(=a_revoke_of_an_unknown_device)'` (round 5)
- exit 0: `cargo nextest run -p mu-cli --test pairing --locked -E 'test(=a_revoke_with_a_copy_that_stays)'` (round 5)
- exit 0: `cargo nextest run -p mu-cli --test pairing --locked -E 'test(=a_revoked_device_cannot_connect)'` (round 5)
- exit 0: `cargo nextest run -p mu-server --lib --locked -E 'test(=presence::store::tests::four_opens_of_the_format_1)'` (round 5)
- exit 0: `cargo nextest run -p mu-server --test presence --locked -E 'test(=a_copy_from_an_earlier_start)'` (round 5)
- exit 0: `cargo nextest run -p mu-server --test presence --locked -E 'test(=a_copy_that_stays_after_a_failed_write)'` (round 5)
- exit 0: `cargo nextest run -p mu-server --test presence --locked -E 'test(=a_copy_that_the_server_cannot_delete)'` (round 5)
- exit 0: `cargo nextest run -p mu-server --test presence --locked -E 'test(=a_copy_with_the_same_data)'` (round 5)
- exit 0: `cargo nextest run -p mu-server --test presence --locked -E 'test(=a_deletion_runs_again_after_a_new_report)'` (round 5)
- exit 0: `cargo nextest run -p mu-server --test presence --locked -E 'test(=a_failed_write_after_a_copy_that_stays)'` (round 5)
- exit 0: `cargo nextest run -p mu-server --test presence --locked -E 'test(=a_file_of_the_current_format)'` (round 5)
- exit 0: `cargo nextest run -p mu-server --test presence --locked -E 'test(=a_file_that_is_no_copy_stays)'` (round 5)
- exit 0: `cargo nextest run -p mu-server --test presence --locked -E 'test(=a_forget_deletes_the_copies)'` (round 5)
- exit 0: `cargo nextest run -p mu-server --test presence --locked -E 'test(=a_path_that_the_server_cannot_write)'` (round 5)
- exit 0: `cargo nextest run -p mu-server --test presence --locked -E 'test(=a_revoke_deletes_the_copies)'` (round 5)
- exit 0: `cargo nextest run -p mu-server --test presence --locked -E 'test(=a_revoke_that_fails_can_run_again)'` (round 5)
- exit 0: `cargo nextest run -p mu-server --test presence --locked -E 'test(=a_revoke_with_a_presence_file_that_the_server_cannot_use)'` (round 5)
- exit 0: `cargo nextest run -p mu-server --test presence --locked -E 'test(=a_revoke_with_no_record_deletes_the_copies)'` (round 5)
- exit 0: `cargo nextest run -p mu-server --test presence --locked -E 'test(=a_start_that_removes_a_record_keeps_the_copies)'` (round 5)
- exit 0: `cargo nextest run -p mu-server --test presence --locked -E 'test(=a_write_with_no_removed_record_keeps_the_copies)'` (round 5)
- exit 0: `cargo nextest run -p mu-server --test presence --locked -E 'test(=another_thing_at_the_path_of_the_copy)'` (round 5)
- exit 0: `cargo nextest run -p mu-server --test presence --locked -E 'test(=the_copy_of_the_format_1)'` (round 5)
- exit 0: `cargo nextest run -p mu-server --test presence --locked -E 'test(=two_copies_from_earlier_starts)'` (round 5)

## Dropped

None.

## Lens notes

- verify: unlisted-edge: if the server cannot read the directory of the journal at a revoke, mu device revoke names the directory and not each copy. D3 of design.md decides this, and a_directory_that_cannot_be_read_is_named tests it, but no scenario states it.
- verify: The doc comment of Registry::revoke in crates/mu-server/src/devices/registry.rs has one line (216) that is much longer than its neighbours. It has no consequence.
- verify: The read checks of tasks 1.1, 3.1 and 3.2 hold: explore.md A1, stored-data.md lines 75 to 91 and devices.md lines 156 to 158 make the statements.
- verify: The assertion of a_failed_revoke_does_not_say_revoked now looks for the device file with a colon after it, so the name of the copy no longer satisfies it (rows R-14 and R-15 of prior.json).
- verify: unlisted-edge: a presence file that opens at the start and is damaged while the server runs. A forget then still deletes the copies, because `unusable` is set only at the start. The spec defines a file that the server cannot use by its open, so no requirement breaks.
- verify: four_opens_of_the_format_1 counts two records, of `desk` and of a paired device, and checks no name. The scenario names `desk` and `attic`. The count, the format 1 of the one copy and the value check of four_opens_make_one_copy still fail without the lock or with lost data.
- verify: The four opens run as threads of one process. That another process waits too rests on the file lock of SQLite, which the project does not own.
- verify: The waits of the new presence tests hold: `Log::wait` sees the warning of `Presence::save`, which comes after the write ended and after the mark for the next deletion is set.

## Ledger

| id | first | last | severity | scope | consequence | location | disposition | basis | fixed_after | override | judge | claim |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| R-1 | 1 | 3 | blocker | deviates-design | unmet-requirement | ["artifact",["specs/device-presence/spec.md","Requirement: A removed record leaves no copy"],"write one warning that names the copy into its log, and try again at its next write"] | resolved | resolved in round 3 from fixed 0012ffbb9e044b222e1ff7faf51cb6f7ee0e7f58 | 1 |  | severity? should-fix 0.65 | If a copy cannot be deleted at a forget and the same device then reports again, the next write does not try the deletion again. put_back keeps only the key, and the next Changes gives that key a value, so D5 sees no removed record. That write succeeds, has_warned resets, and the copy stays with no more notice. |
| R-2 | 1 | 3 | blocker | beyond-scope | drift | ["artifact",["design.md","D3: The deletion of the copies"],"takes each regular file whose name is the name of the file, `.format-`, a number"] | resolved | resolved in round 3 from fixed db8612372c9bab85f11143f5e9521acdd57f6ce6 | 1 |  | scope? in-change 0.60; severity? should-fix 0.60 | D3 matches copy names by its own `.format-` text, a third copy of the name form after `format_copy::copy_path` and the line that `migrate_verb.rs` builds. The Reuse row keeps `format_copy.rs` unchanged, so the module that owns the name cannot recognise it. |
| R-3 | 1 | 3 | should-fix | deviates-design | unmet-requirement | ["artifact",["design.md","D5: The presence file"],"it warns one time, puts the changes back, and the next write tries again"] | resolved | resolved in round 3 from fixed 0012ffbb9e044b222e1ff7faf51cb6f7ee0e7f58 | 1 |  | scope? in-change 0.76 | D5 says that the task puts the changes back and the next write tries again. At head, put_back keeps only the keys, and each write computes the rows again from memory. If the client attaches again after a failed deletion, or within the 750 ms before the first write, the row has a value and no copy is deleted or tried again. |
| R-4 | 1 | 3 | should-fix | in-change | wrong-behaviour | ["artifact",["design.md","D4: The revoke and the device file"],"turns the error into `failed_precondition`, with a text that says that the device is revoked"] | resolved | resolved in round 3 from fixed 0012ffbb9e044b222e1ff7faf51cb6f7ee0e7f58 | 1 |  | severity? blocker 0.62 | pap-2: D4 gives the error of the deletion through the same result as the errors of the device file, and tells the API to answer each one with a text that says that the device is revoked. An open, a lookup or a removal that fails leaves the device paired, and D4 names nothing that tells the two cases apart.; ped-2: Registry::revoke gives one PrivateFileError for a copy that stays and for a device that it could not remove, and D4 maps the error to a text that says the device is revoked. No task tests the other side: a revoke whose open or removal fails must not say that the device is revoked. The existing tests of a failed revoke only look for the file name and the mode, so they pass with the false text. |
| R-5 | 1 | 3 | should-fix | in-change | false-test | ["artifact",["specs/device-presence/spec.md","Requirement: The server copies a presence file before it moves it"],"take the first free path with `.2`, `.3` and so on after it"] | resolved | resolved in round 3 from fixed 0012ffbb9e044b222e1ff7faf51cb6f7ee0e7f58 | 1 |  |  | No scenario and no task names the case where both the first name and .2 are in use. Code that tries only .2 and renames over it passes each planned scenario and replaces a good copy, which I2 forbids. |
| R-6 | 1 | 3 | should-fix | in-change | false-test | ["artifact",["design.md","D5: The presence file"],"A position that goes with no record deletes no copy."] | resolved | resolved in round 3 from fixed 0012ffbb9e044b222e1ff7faf51cb6f7ee0e7f58 | 1 |  | severity? blocker 0.72 | D5 says that only a removed record deletes copies, and that a position that goes with no record deletes none. Task 2.2 has only a Make sure sentence for the report and no named test, and nothing covers the position. A write that deletes the copies each time passes each planned test, and the person loses the only good copy at the first report. |
| R-7 | 1 | 3 | should-fix | in-change | unmet-requirement | ["artifact",["specs/device-presence/spec.md","Requirement: The server copies a presence file before it moves it"],"unless a copy with the same data exists"] | resolved | resolved in round 3 from fixed 0012ffbb9e044b222e1ff7faf51cb6f7ee0e7f58 | 1 |  |  | The search of D2 stops at the first free name, so it does not see an equal copy at a later name. With .format-1 of other data, .format-1.2 deleted by the person and an equal .format-1.3, the server writes a second copy with the same data at .format-1.2. The guide tells a person that they can remove a copy, so a gap is possible. |
| R-8 | 1 | 3 | should-fix | deviates-design | unmet-requirement | ["artifact",["specs/device-pairing/spec.md","Requirement: A revoke leaves no copy of the device file"],"say that the device is revoked, and name the copy"] | resolved | resolved in round 3 from fixed 0012ffbb9e044b222e1ff7faf51cb6f7ee0e7f58 | 1 |  | severity? blocker 0.61 | D3 names only the first copy that stays, and each planned test has one such copy. With two, mu device revoke names one. The person deletes it, a second revoke finds no device, and the other copy, which can pair the revoked device again, stays with no notice. |
| R-9 | 1 | 3 | should-fix | beyond-scope | drift | ["artifact",["design.md","D2: The name of the copy"],"If the name holds a regular file with the same bytes as the part"] | resolved | resolved in round 3 from fixed db8612372c9bab85f11143f5e9521acdd57f6ce6 | 1 |  |  | D2 needs a test that a plain file at a copy name holds the same bytes as the part. The journal migration has this in `same_bytes`, which `## Reuse` does not name, so `mu-identity` would get a second one. |
| R-10 | 1 | 3 | suggestion | in-change |  | ["artifact",["design.md","D2: The name of the copy"],"because each build with this change writes it only under the lock"] | resolved | resolved in round 3 from fixed 0012ffbb9e044b222e1ff7faf51cb6f7ee0e7f58 | 1 |  |  | A build without this change that opens the old file at the same time is not harmless, as R5 of the exploration says. It removes the fixed part file with no lock, and its rename can put a copy of the migrated file over the good copy. Not covered does not list this. |
| R-11 | 1 | 3 | suggestion | in-change |  | ["artifact",["proposal.md","What Changes"],"`mu device revoke` deletes the copies of the device file and of the presence file."] | resolved | resolved in round 3 from fixed 0012ffbb9e044b222e1ff7faf51cb6f7ee0e7f58 | 1 |  | severity? should-fix 0.67 | A revoke of a paired device with no presence record deletes no copy of the presence file: Inner::remove marks nothing, so no write runs. The proposal says without a condition that a revoke deletes these copies. An older copy can still hold a record of the device. |
| R-12 | 1 | 3 | suggestion | in-change |  | ["path","crates/mu-server/src/presence/store.rs",154] | resolved | resolved in round 3 from fixed 0012ffbb9e044b222e1ff7faf51cb6f7ee0e7f58 | 1 |  | severity? should-fix 0.73 | open_with reads the old format before the open takes the lock. An open that waited while another one moved the file then logs that the file moved from the format 1, with the count 0, although it moved nothing. |
| R-13 | 1 | 3 | suggestion | in-change |  | ["path","crates/mu-identity/src/private_file.rs",324] | resolved | resolved in round 3 from fixed 0012ffbb9e044b222e1ff7faf51cb6f7ee0e7f58 | 1 |  | severity? should-fix 0.67 | keep_copy refuses a copy that the group or others can read, or that another user owns, through look. D2 asks only for a regular file with the same bytes, so an equal copy with the mode 0644 counts as the copy, and neither the specs nor Not covered say so. |
| R-14 | 3 | 4 | should-fix | in-change | false-test | ["path","crates/mu-cli/tests/pairing.rs",619] | resolved | resolved in round 4 from fixed 7f88f03405daa65b09256275b06a1e09d96efdbf | 3 |  |  | a_failed_revoke_does_not_say_revoked looks for `j.db.devices` in stderr, and the path of the unreadable copy, `j.db.devices.format-1`, also holds that text. If a failed removal gave the error of the copies in the place of the error of the device file, stderr would name only the copy, and the test would still pass. |
| R-15 | 3 | 4 | blocker | in-change | unmet-requirement | ["artifact",["review","requirement"],"A revoke leaves no copy of the device file"] | resolved | resolved in round 4 from fixed 7f88f03405daa65b09256275b06a1e09d96efdbf | 3 |  |  | the requirement 'A revoke leaves no copy of the device file' is PARTIAL: The code holds for the whole sentence and for each scenario. Only a test is weak: in the scenario `A revoke that fails`, the assertion that stderr names `<journal>.devices` also passes if stderr names only `<journal>.devices.format-1`, so no test proves that part of the THEN. The fix is one line in the test, as ver-1 says. |

## Reviewed files

| path | content | patch |
|---|---|---|
| .changes/unreleased/Changed-20261229-095639.979.yaml | 2b27c8588c58bc5d5a8b943daaf648c7f363fdf3 | sha256:5aa97a36b766b1fd4510b5e71282ae6a639bc5bbc73e83b8a87ffdca0c952df2 |
| .changes/unreleased/Fixed-20261229-095640.006.yaml | 054de0ebe0071c2c6c21a1b698189d2a1525d64d | sha256:923c4385ab8c1a28a51724829fbd607337de0b08b26c19f30ad62e9cbf3728cf |
| crates/mu-cli/src/migrate_verb.rs | 422199df872f0e9e8865a84cff435da23e760bad | sha256:5ef83150ae90e6dcff354ce4a3d3e41240d4219ad8d24fc933be5904444fadec |
| crates/mu-cli/tests/pairing.rs | 053da62e7801875886f254c3d6bd03ef2535dc65 | sha256:c3c973ed204484afa35fcfcdf5b03e9a5e3e17d2f4653f450c8715f974940012 |
| crates/mu-client/src/client.rs | a05a318e038ff70b0f6604981044fc84289b5f99 | sha256:e209dc7b32a6ea9d5547344a25b8f5b9bc2a723bbd717985b81be98bf669fcf7 |
| crates/mu-config/src/format_copy.rs | 806f73eaadb71d22bb02867a49c3fb2c50deca40 | sha256:0fa977efc0e36c576b0f2b348548f0a244133dfc331f3c195bb15e4a87e44d66 |
| crates/mu-identity/src/private_file.rs | 7068e831c26718a17618affd3d521e1d9d45f3b7 | sha256:a5124f0e4964de2ea3730f2d9f2fdc7637b7332b1e7fb5a4cf7c92f68a604abc |
| crates/mu-proto/proto/mu/v1/portal.proto | 49e4441549c0956c4acdf9a721dc1976161ae4e9 | sha256:2f85ceeaff1781aac75d1d6db5245ffe3119539e65bd2c248221b831249ebc95 |
| crates/mu-server/src/devices.rs | 0c2f61c2c0989c816984b6e1bc4cd55d6b4027a7 | sha256:9f599fec43ca677b67f685502a66f7430bf77624e6eedcec5ee787861540a40f |
| crates/mu-server/src/devices/api.rs | 19beb9e350803c51c2a7c87cf46125fb771e25c5 | sha256:df61af1f42aca5cbb53e039f5d955266976863b077770e0fe974bb1c04382e22 |
| crates/mu-server/src/devices/listener.rs | 6718243e0c4d2808fc3d55c32299db378698eef5 | sha256:9a9be391dd3a9c6d2f54b407bedc7c3eb49c84e788ceed247bb13359a4afd2a7 |
| crates/mu-server/src/devices/registry.rs | 135143147f0a9384d2106b9dc7ff18f9726918e2 | sha256:9854f63adc4661bb40503e0aa76b0f6d4ad19e8068589aadb91c4905ad6affb8 |
| crates/mu-server/src/devices/store.rs | 15f158efca1d191cfd4976c003880246660388c7 | sha256:dd380d3e3e188c860cd23f2e18c840c792b305ac49c654d35fb47addafa70a5c |
| crates/mu-server/src/presence.rs | 9d740385f5515e10bf024df9d89806af11a61688 | sha256:9822684c294ea2e815c69a68e117f8873bacbd8131b09759643a7ff1a7eae71e |
| crates/mu-server/src/presence/store.rs | ca1ebbf8de3628f4f0583ca402ffc5df4d1ada67 | sha256:dc1d8229fa31f5488870cc17f4943bbeafba351a752874339e5920c64308aacd |
| crates/mu-server/tests/presence.rs | 08a7ab3773468f57f13e4cf4ae877769460f0976 | sha256:0ac9e2d1607b24537f89e8d369a0478aacc643b2bb5561636046554ea499a893 |
| docs/src/content/docs/contributing/stored-data.md | 3877578b7cc87d6e7a97ec3ac990654cbf2d3b5f | sha256:5007ad53ded19bcc003e3e40f56f3f3a64a763e86cdc944d9fafa1610452e502 |
| docs/src/content/docs/guides/devices.md | 724dc16e7da6e204e784a566b25b057cd9685158 | sha256:3e09694217625e0ea15b7a2e9efc991c75b15c727aa24d196116c6663ce2a0b7 |
| openspec/changes/format-copies/.openspec.yaml | cca37c081513199dba7ea8ba631ae33187eb2592 |  |
| openspec/changes/format-copies/clarify.md | cfdae4dd3af4e65fd624be6cc363d8c5ddc1c900 |  |
| openspec/changes/format-copies/design.md | 0c60dc0616df18f9c5ffeed43da97ee68a512924 |  |
| openspec/changes/format-copies/explore.md | 05e2f5a0c6d8acde3c5a8c84856f821dd2d1b3c5 |  |
| openspec/changes/format-copies/proposal.md | 8b4a71d2bffa282b0af61009fab0d61510e0650e |  |
| openspec/changes/format-copies/specs/device-pairing/spec.md | 90b65328018c43f865dd6d083e1e7af4a9c9101d |  |
| openspec/changes/format-copies/specs/device-presence/spec.md | b458d4840627f2c523758266b35c183cb1e9be35 |  |
| openspec/changes/format-copies/tasks.md | sha256:a4e8b3ea2f7c2a35afad4b8727a6c24d60601ff9fdbccd2e53671ad5a6a4436a |  |
| openspec/review.json | absent |  |

## Plan review (2026-12-29)

Verdict approve at head a97cd767ba38af3d801d58ce2f005f0173903f37.

### Findings

| id | lens | severity | scope | claim | evidence | action | mark | judge | consequence |
|---|---|---|---|---|---|---|---|---|---|

### Coverage matrix

| scenario | covered by | status | verified | added |
|---|---|---|---|---|

### Not run

Plan phase: no verification runs.
