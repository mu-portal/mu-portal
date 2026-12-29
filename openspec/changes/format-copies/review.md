---
verdict: changes-requested
phase: plan
reviewed_at: 2026-12-29T01:59:48+00:00
head: cd56d9f6264d0ae857deb1f0a5000bbd3ab32c4d
round: 1
next_id: 14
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
| Two processes that open one file of an old format at one time leave one good copy of the old format, and neither removes the part file of the other. | goal | One open at a time moves a presence file |
| Decide what happens to a copy from an earlier run that is older than the data. Keep both: mu leaves the old copy alone and saves the new one as `.format-1.2`, the next free name. | goal | The server copies a presence file before it moves it |
| Decide how long a copy stays, and whether a forget or a revoke also edits it. No time limit, but a forget or a revoke also deletes the copies of the files that it changes. | goal | A removed record leaves no copy; A revoke leaves no copy of the device file |
| One process at a time copies and migrates a private file. A second one waits, and then finds the file in the new format. | what-changes | One open at a time moves a presence file |
| mu never replaces a copy and never refuses a migration because of an old one. If the name `<file>.format-<n>` is in use, the copy gets the next free name: `<file>.format-<n>.2`, then `.3`. | what-changes | The server copies a presence file before it moves it |
| If a copy with the same data exists, mu writes no second one. | what-changes | The server copies a presence file before it moves it |
| `mu device revoke` deletes the copies of the device file and of the presence file. `mu device forget` deletes the copies of the presence file. | what-changes | A removed record leaves no copy; A revoke leaves no copy of the device file |

## Findings

| id | lens | severity | scope | claim | evidence | action | mark | judge | consequence |
|---|---|---|---|---|---|---|---|---|---|
| R-1 | plan-edges | blocker | deviates-design | If a copy cannot be deleted at a forget and the same device then reports again, the next write does not try the deletion again. put_back keeps only the key, and the next Changes gives that key a value, so D5 sees no removed record. That write succeeds, has_warned resets, and the copy stays with no more notice. | specs/device-presence/spec.md > Requirement: A removed record leaves no copy — "write one warning that names the copy into its log, and try again at its next write"; scope basis: design.md > D5: The presence file — "The task that writes needs no change" | Keep a mark of its own, such as a flag in Unsaved that Inner::remove sets and put_back restores, and let Changes carry it to PresenceFile::write. Say so in D5 and task 2.2. Add a test to crates/mu-server/tests/presence.rs: forget desk with a copy that cannot be read, make the copy readable, let desk report again, stop the server, and assert that the copy is gone. No planned test covers the retry. |  | severity? should-fix 0.65 | unmet-requirement |
| R-2 | plan-fit | blocker | beyond-scope | D3 matches copy names by its own `.format-` text, a third copy of the name form after `format_copy::copy_path` and the line that `migrate_verb.rs` builds. The Reuse row keeps `format_copy.rs` unchanged, so the module that owns the name cannot recognise it. | design.md > D3: The deletion of the copies — "takes each regular file whose name is the name of the file, `.format-`, a number"; scope basis: design.md > Goals / Non-Goals — "A change of `crates/mu-config` or of the copy of the journal." | Put the recognition of a copy name (number, optional `.<k>`, `.part`) in `format_copy.rs` beside `copy_path` and `part_path`, have D2 and D3 use it, and have `migrate_verb.rs` print `format_copy::copy_path`. This needs the owner to lift the non-goal on `mu-config`, or to wait for `key-arguments` to land. |  | scope? in-change 0.60; severity? should-fix 0.60 | drift |
| R-3 | plan-approach | should-fix | deviates-design | D5 says that the task puts the changes back and the next write tries again. At head, put_back keeps only the keys, and each write computes the rows again from memory. If the client attaches again after a failed deletion, or within the 750 ms before the first write, the row has a value and no copy is deleted or tried again. | design.md > D5: The presence file — "it warns one time, puts the changes back, and the next write tries again"; scope basis: design.md > D5: The presence file — "deletes the copies if a record of `Changes` has no value" | In D5, let Inner::remove set a flag in Unsaved that says that a record went. Carry it in Changes, delete the copies when it is set, and set it again in put_back. Add a test with a client that attaches again before the next write. |  | scope? in-change 0.76 | unmet-requirement |
| R-4 | plan-approach,plan-edges | should-fix | in-change | pap-2: D4 gives the error of the deletion through the same result as the errors of the device file, and tells the API to answer each one with a text that says that the device is revoked. An open, a lookup or a removal that fails leaves the device paired, and D4 names nothing that tells the two cases apart.; ped-2: Registry::revoke gives one PrivateFileError for a copy that stays and for a device that it could not remove, and D4 maps the error to a text that says the device is revoked. No task tests the other side: a revoke whose open or removal fails must not say that the device is revoked. The existing tests of a failed revoke only look for the file name and the mode, so they pass with the false text. | design.md > D4: The revoke and the device file — "turns the error into `failed_precondition`, with a text that says that the device is revoked" | pap-2: State in D4 that a revoke that took effect gives the error of the deletion as a value of its success, apart from the error of the device file. Only that value gets the text that the device is revoked. State that an error of the removal wins over one of the deletion.; ped-2: State in D4 that the result of a revoke tells a copy that stays from a revoke that failed, and what wins when both fail. Add to task 2.3 a test in which the removal of the device fails, also with a copy that stays, and assert that stderr does not say that laptop is revoked. |  | severity? blocker 0.62 | wrong-behaviour |
| R-5 | plan-edges | should-fix | in-change | No scenario and no task names the case where both the first name and .2 are in use. Code that tries only .2 and renames over it passes each planned scenario and replaces a good copy, which I2 forbids. | specs/device-presence/spec.md > Requirement: The server copies a presence file before it moves it — "take the first free path with `.2`, `.3` and so on after it" | Say in task 1.3 that another_copy_gets_the_next_name starts with other copies at .format-1 and .format-1.2, and asserts that both keep their bytes and that the new copy is at .format-1.3. |  |  | false-test |
| R-6 | plan-edges | should-fix | in-change | D5 says that only a removed record deletes copies, and that a position that goes with no record deletes none. Task 2.2 has only a Make sure sentence for the report and no named test, and nothing covers the position. A write that deletes the copies each time passes each planned test, and the person loses the only good copy at the first report. | design.md > D5: The presence file — "A position that goes with no record deletes no copy." | Name a test in task 2.2, such as a_write_with_no_removed_record_keeps_the_copies in crates/mu-server/tests/presence.rs. It starts from the format 1, lets a client report, restores a journal that drops a position, stops the server, and asserts that the copy has the same bytes. |  | severity? blocker 0.72 | false-test |
| R-7 | plan-edges | should-fix | in-change | The search of D2 stops at the first free name, so it does not see an equal copy at a later name. With .format-1 of other data, .format-1.2 deleted by the person and an equal .format-1.3, the server writes a second copy with the same data at .format-1.2. The guide tells a person that they can remove a copy, so a gap is possible. | specs/device-presence/spec.md > Requirement: The server copies a presence file before it moves it — "unless a copy with the same data exists" | Let D2 compare the part with each existing copy of the format before it takes the first free name, and add the gap to a_copy_with_the_same_data_stays in task 1.3. Or limit the requirement to the names before the first free one, and list the gap under Not covered. |  |  | unmet-requirement |
| R-8 | plan-edges | should-fix | deviates-design | D3 names only the first copy that stays, and each planned test has one such copy. With two, mu device revoke names one. The person deletes it, a second revoke finds no device, and the other copy, which can pair the revoked device again, stays with no notice. | specs/device-pairing/spec.md > Requirement: A revoke leaves no copy of the device file — "say that the device is revoked, and name the copy"; scope basis: design.md > D3: The deletion of the copies — "At the end it gives an error that names the first such file." | Let the error of D3 name each copy that stays, and let a_copy_that_stays_is_named in task 2.1 use two copies that cannot be deleted and look for both paths. |  | severity? blocker 0.61 | unmet-requirement |
| R-9 | plan-fit | should-fix | beyond-scope | D2 needs a test that a plain file at a copy name holds the same bytes as the part. The journal migration has this in `same_bytes`, which `## Reuse` does not name, so `mu-identity` would get a second one. | design.md > D2: The name of the copy — "If the name holds a regular file with the same bytes as the part"; scope basis: design.md > Goals / Non-Goals — "A change of `crates/mu-config` or of the copy of the journal." | Move `same_bytes` to `crates/mu-config/src/format_copy.rs` with an `io::Error` result, call it from the journal migration and from `keep_copy`, and name it in `## Reuse`. `mu-identity` cannot use it where it is now. |  |  | drift |
| R-10 | plan-approach | suggestion | in-change | A build without this change that opens the old file at the same time is not harmless, as R5 of the exploration says. It removes the fixed part file with no lock, and its rename can put a copy of the migrated file over the good copy. Not covered does not list this. | design.md > D2: The name of the copy — "because each build with this change writes it only under the lock" | Add to Not covered: an earlier build that opens the same old file at the same time can still replace the part file or the copy. |  |  |  |
| R-11 | plan-edges | suggestion | in-change | A revoke of a paired device with no presence record deletes no copy of the presence file: Inner::remove marks nothing, so no write runs. The proposal says without a condition that a revoke deletes these copies. An older copy can still hold a record of the device. | proposal.md > What Changes — "`mu device revoke` deletes the copies of the device file and of the presence file." | List the case under Not covered of design.md and add the condition to the proposal, or let a revoke always ask for the deletion. |  | severity? should-fix 0.67 |  |
| R-12 | plan-edges | suggestion | in-change | open_with reads the old format before the open takes the lock. An open that waited while another one moved the file then logs that the file moved from the format 1, with the count 0, although it moved nothing. | crates/mu-server/src/presence/store.rs:154 — "let from = sqlite_header(path)" | Log the line only if the hook to_ids ran in this open, or list the case under Not covered. |  | severity? should-fix 0.73 |  |
| R-13 | plan-edges | suggestion | in-change | keep_copy refuses a copy that the group or others can read, or that another user owns, through look. D2 asks only for a regular file with the same bytes, so an equal copy with the mode 0644 counts as the copy, and neither the specs nor Not covered say so. | crates/mu-identity/src/private_file.rs:324 — "match look(&copy).map_err(\|error\| failed(error.to_string()))? {" | Say in D2 that an equal copy counts only if it is private, and that each other one keeps its name and the search goes on. Or list the case under Not covered. |  | severity? should-fix 0.67 |  |

## Repeats

None.

## Accepted

None.

## Rounds

| round | phase | kind | head | digest | specs | verdict | new | repeats | regressions | resolved | decision |
|---|---|---|---|---|---|---|---|---|---|---|---|
| 1 | plan | pass | cd56d9f6264d0ae857deb1f0a5000bbd3ab32c4d | 5245169e7a4c596228fa1baecd097dca58e4b4b7ceffacbb52294bcc6544b079 | 1cb035a05ca9 | changes-requested | 13 | 0 | 0 | 0 |  |

## Judge

judge: 26 questions, 0.001 USD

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

- plan-approach: The order of D1 agrees with the source of libsqlite3-sys 0.40.0: a commit in the exclusive mode keeps the lock, and the first read after the mode NORMAL frees it and deletes the rollback journal.
- plan-approach: rusqlite_migration 2.9.0 reads user_version in goto before goto_up starts its transaction, as the Context of design.md says.
- plan-approach: open_with in crates/mu-server/src/presence/store.rs reads the old format before the open. So an open that waited for the lock of D1 also logs that it moved the file, with 0 values gone. The author can take the format from the open instead.
- plan-approach: The main requirement 'mu device revoke removes a device' states the exit status 0 with no exception, and the new requirement gives the status 1 for a copy that stays. The delta does not change the main text.
- plan-approach: D5 deletes no copy of the presence file at a revoke of a device with no presence record. The delta requirement agrees with D5, and the item of What Changes states no such condition.
- plan-edges: I1: One connection at a time runs the copy and the migration of a private file \| enforced at connect in crates/mu-identity/src/private_file.rs (tasks 1.2) \| boundary test four_opens_make_one_copy, four_opens_of_the_format_1
- plan-edges: I2: No step replaces a file at the name of a copy \| enforced at keep_copy (task 1.3) \| boundary test another_copy_gets_the_next_name, with one used name only as planned (ped-3)
- plan-edges: I3: No migration runs before a whole copy is in its place \| enforced at keep_copy, sync_and_rename \| boundary test a_copy_that_fails_stops_the_move
- plan-edges: I4: The deletion takes only a copy of the kind or a part file \| enforced at the function of D3 (task 2.1) \| boundary test only_a_copy_of_the_kind_is_deleted, with a link, a directory, another kind and another ending
- plan-edges: I5: A copy that stays never stops a revoke \| enforced at Registry::revoke (task 2.3) \| boundary test a_revoke_with_a_copy_that_stays; the other side is open (ped-2)
- plan-edges: I6: The open connection holds no exclusive lock after the open \| enforced at the end of connect (D1) \| boundary test: existing tests open a second connection while the first is open, such as a_device_file_that_fails_after_the_revoke_keeps_no_record in crates/mu-server/src/devices/api.rs
- plan-edges: I7: Only a removed record deletes a copy of the presence file \| enforced at PresenceFile::write (task 2.2) \| boundary test none (ped-4)
- plan-edges: I8: A deletion that failed runs again at the next write \| enforced at none for a device that reports again (ped-1) \| boundary test none
- plan-edges: I9: A copy with the same data gets no second copy \| enforced at keep_copy, up to the first free name only (ped-5) \| boundary test a_copy_with_the_same_data_stays
- plan-edges: I10: Each copy that stays is named \| enforced for the first one only (ped-6) \| boundary test a_copy_that_stays_is_named
- plan-edges: I11: A file that a later build moved during the wait gives the error of a later format \| enforced at the second read of user_version (D1) \| boundary test none; the case needs a stop between the check of the header and the lock, so no finding
- plan-edges: The name of a copy that keep_copy makes and the pattern of D3 could have a property test over the format and the number. mu-identity has no proptest, and a table with a number of two digits in only_a_copy_of_the_kind_is_deleted is enough.
- plan-edges: The -journal file that SQLite keeps in the exclusive mode goes at the first read after NORMAL (pager_end_transaction of libsqlite3-sys 0.40.0). The existing test a_file_of_an_older_format_gets_a_copy compares the whole list of the directory, so it shows a file that stays.
- plan-edges: No enforcement script exists for these invariants, so nothing was run.
- plan-fit: The other rows of ## Reuse fit: connect for the lock, sqlite.rs for the header, Presence::save for the retry and the one warning, and the format-1 test file. No library row of openspec/config.yaml applies to a new component.
- plan-fit: explore.md calls the exclusive locking mode a new pattern, but crates/mu-core/src/journal/file.rs:921 already sets it through a helper that checks the answer of the pragma. mu-identity cannot use that helper, and the lock-file pattern of mu-core/src/lock.rs is rejected in D1 with a reason.
- plan-fit: The next change named in the proposal (#906, a second format of the device file) needs no move or wrap of a planned component.
- plan-fit: explore.md K4 gives the reason for leaving mu-config alone: the change key-arguments owns that crate now.

## Ledger

| id | first | last | severity | scope | consequence | location | disposition | basis | fixed_after | override | judge | claim |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| R-1 | 1 | 1 | blocker | deviates-design | unmet-requirement | ["artifact",["specs/device-presence/spec.md","Requirement: A removed record leaves no copy"],"write one warning that names the copy into its log, and try again at its next write"] | fixed | 0012ffbb9e044b222e1ff7faf51cb6f7ee0e7f58 | 1 |  | severity? should-fix 0.65 | If a copy cannot be deleted at a forget and the same device then reports again, the next write does not try the deletion again. put_back keeps only the key, and the next Changes gives that key a value, so D5 sees no removed record. That write succeeds, has_warned resets, and the copy stays with no more notice. |
| R-2 | 1 | 1 | blocker | beyond-scope | drift | ["artifact",["design.md","D3: The deletion of the copies"],"takes each regular file whose name is the name of the file, `.format-`, a number"] | fixed | db8612372c9bab85f11143f5e9521acdd57f6ce6 | 1 |  | scope? in-change 0.60; severity? should-fix 0.60 | D3 matches copy names by its own `.format-` text, a third copy of the name form after `format_copy::copy_path` and the line that `migrate_verb.rs` builds. The Reuse row keeps `format_copy.rs` unchanged, so the module that owns the name cannot recognise it. |
| R-3 | 1 | 1 | should-fix | deviates-design | unmet-requirement | ["artifact",["design.md","D5: The presence file"],"it warns one time, puts the changes back, and the next write tries again"] | fixed | 0012ffbb9e044b222e1ff7faf51cb6f7ee0e7f58 | 1 |  | scope? in-change 0.76 | D5 says that the task puts the changes back and the next write tries again. At head, put_back keeps only the keys, and each write computes the rows again from memory. If the client attaches again after a failed deletion, or within the 750 ms before the first write, the row has a value and no copy is deleted or tried again. |
| R-4 | 1 | 1 | should-fix | in-change | wrong-behaviour | ["artifact",["design.md","D4: The revoke and the device file"],"turns the error into `failed_precondition`, with a text that says that the device is revoked"] | fixed | 0012ffbb9e044b222e1ff7faf51cb6f7ee0e7f58 | 1 |  | severity? blocker 0.62 | pap-2: D4 gives the error of the deletion through the same result as the errors of the device file, and tells the API to answer each one with a text that says that the device is revoked. An open, a lookup or a removal that fails leaves the device paired, and D4 names nothing that tells the two cases apart.; ped-2: Registry::revoke gives one PrivateFileError for a copy that stays and for a device that it could not remove, and D4 maps the error to a text that says the device is revoked. No task tests the other side: a revoke whose open or removal fails must not say that the device is revoked. The existing tests of a failed revoke only look for the file name and the mode, so they pass with the false text. |
| R-5 | 1 | 1 | should-fix | in-change | false-test | ["artifact",["specs/device-presence/spec.md","Requirement: The server copies a presence file before it moves it"],"take the first free path with `.2`, `.3` and so on after it"] | fixed | 0012ffbb9e044b222e1ff7faf51cb6f7ee0e7f58 | 1 |  |  | No scenario and no task names the case where both the first name and .2 are in use. Code that tries only .2 and renames over it passes each planned scenario and replaces a good copy, which I2 forbids. |
| R-6 | 1 | 1 | should-fix | in-change | false-test | ["artifact",["design.md","D5: The presence file"],"A position that goes with no record deletes no copy."] | fixed | 0012ffbb9e044b222e1ff7faf51cb6f7ee0e7f58 | 1 |  | severity? blocker 0.72 | D5 says that only a removed record deletes copies, and that a position that goes with no record deletes none. Task 2.2 has only a Make sure sentence for the report and no named test, and nothing covers the position. A write that deletes the copies each time passes each planned test, and the person loses the only good copy at the first report. |
| R-7 | 1 | 1 | should-fix | in-change | unmet-requirement | ["artifact",["specs/device-presence/spec.md","Requirement: The server copies a presence file before it moves it"],"unless a copy with the same data exists"] | fixed | 0012ffbb9e044b222e1ff7faf51cb6f7ee0e7f58 | 1 |  |  | The search of D2 stops at the first free name, so it does not see an equal copy at a later name. With .format-1 of other data, .format-1.2 deleted by the person and an equal .format-1.3, the server writes a second copy with the same data at .format-1.2. The guide tells a person that they can remove a copy, so a gap is possible. |
| R-8 | 1 | 1 | should-fix | deviates-design | unmet-requirement | ["artifact",["specs/device-pairing/spec.md","Requirement: A revoke leaves no copy of the device file"],"say that the device is revoked, and name the copy"] | fixed | 0012ffbb9e044b222e1ff7faf51cb6f7ee0e7f58 | 1 |  | severity? blocker 0.61 | D3 names only the first copy that stays, and each planned test has one such copy. With two, mu device revoke names one. The person deletes it, a second revoke finds no device, and the other copy, which can pair the revoked device again, stays with no notice. |
| R-9 | 1 | 1 | should-fix | beyond-scope | drift | ["artifact",["design.md","D2: The name of the copy"],"If the name holds a regular file with the same bytes as the part"] | fixed | db8612372c9bab85f11143f5e9521acdd57f6ce6 | 1 |  |  | D2 needs a test that a plain file at a copy name holds the same bytes as the part. The journal migration has this in `same_bytes`, which `## Reuse` does not name, so `mu-identity` would get a second one. |
| R-10 | 1 | 1 | suggestion | in-change |  | ["artifact",["design.md","D2: The name of the copy"],"because each build with this change writes it only under the lock"] | fixed | 0012ffbb9e044b222e1ff7faf51cb6f7ee0e7f58 | 1 |  |  | A build without this change that opens the old file at the same time is not harmless, as R5 of the exploration says. It removes the fixed part file with no lock, and its rename can put a copy of the migrated file over the good copy. Not covered does not list this. |
| R-11 | 1 | 1 | suggestion | in-change |  | ["artifact",["proposal.md","What Changes"],"`mu device revoke` deletes the copies of the device file and of the presence file."] | fixed | 0012ffbb9e044b222e1ff7faf51cb6f7ee0e7f58 | 1 |  | severity? should-fix 0.67 | A revoke of a paired device with no presence record deletes no copy of the presence file: Inner::remove marks nothing, so no write runs. The proposal says without a condition that a revoke deletes these copies. An older copy can still hold a record of the device. |
| R-12 | 1 | 1 | suggestion | in-change |  | ["path","crates/mu-server/src/presence/store.rs",154] | fixed | 0012ffbb9e044b222e1ff7faf51cb6f7ee0e7f58 | 1 |  | severity? should-fix 0.73 | open_with reads the old format before the open takes the lock. An open that waited while another one moved the file then logs that the file moved from the format 1, with the count 0, although it moved nothing. |
| R-13 | 1 | 1 | suggestion | in-change |  | ["path","crates/mu-identity/src/private_file.rs",324] | fixed | 0012ffbb9e044b222e1ff7faf51cb6f7ee0e7f58 | 1 |  | severity? should-fix 0.67 | keep_copy refuses a copy that the group or others can read, or that another user owns, through look. D2 asks only for a regular file with the same bytes, so an equal copy with the mode 0644 counts as the copy, and neither the specs nor Not covered say so. |

## Reviewed files

| path | content | patch |
|---|---|---|
| openspec/changes/format-copies/.openspec.yaml | cca37c081513199dba7ea8ba631ae33187eb2592 |  |
| openspec/changes/format-copies/clarify.md | cfdae4dd3af4e65fd624be6cc363d8c5ddc1c900 |  |
| openspec/changes/format-copies/design.md | d689c25eaa90b0a731bd531bd51b32722bdc0865 |  |
| openspec/changes/format-copies/explore.md | baa58073fb5c843023b6be0c3ba9951bbce72f4d |  |
| openspec/changes/format-copies/proposal.md | f38774e82a97c15a95861e6783f49c0e6901a521 |  |
| openspec/changes/format-copies/specs/device-pairing/spec.md | bbc964cdd313a94ece6ba68c2dc5875ff6b3e31c |  |
| openspec/changes/format-copies/specs/device-presence/spec.md | 7049479ba728cf7b2729974e09df8cd9585549f9 |  |
| openspec/changes/format-copies/tasks.md | sha256:fce2848108f2a9ea3ef84a505db4ca4adb07e9891e7a01d27e5ba0da0ad230e1 |  |
