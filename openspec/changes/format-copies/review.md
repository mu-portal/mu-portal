---
verdict: approve
phase: plan
reviewed_at: 2026-12-29T14:49:49+00:00
head: a97cd767ba38af3d801d58ce2f005f0173903f37
round: 2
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

## Repeats

None.

## Accepted

None.

## Rounds

| round | phase | kind | head | digest | specs | verdict | new | repeats | regressions | resolved | decision |
|---|---|---|---|---|---|---|---|---|---|---|---|
| 1 | plan | pass | cd56d9f6264d0ae857deb1f0a5000bbd3ab32c4d | 5245169e7a4c596228fa1baecd097dca58e4b4b7ceffacbb52294bcc6544b079 | 1cb035a05ca9 | changes-requested | 13 | 0 | 0 | 0 |  |
| 2 | plan | check | a97cd767ba38af3d801d58ce2f005f0173903f37 | c6b17c04801289dabb47b996db00765f2ea900a7a63b2e8afc61d079e7b9cb41 | 815b9ec6ed91 | approve | 0 | 0 | 0 | 0 |  |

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
| openspec/changes/format-copies/design.md | 0ad024d0f674b9c4cc133ab5572cd0ac1420ed34 |  |
| openspec/changes/format-copies/explore.md | 9a3982dd2dc61f08d793a13666e0f21d2a1ce56c |  |
| openspec/changes/format-copies/proposal.md | 2a39b56a4e8f86d691ff1958d520ca02b3aa2e9c |  |
| openspec/changes/format-copies/specs/device-pairing/spec.md | 90b65328018c43f865dd6d083e1e7af4a9c9101d |  |
| openspec/changes/format-copies/specs/device-presence/spec.md | a7a82b1f0a7e4fe04b5f880013c2c3408b0b2274 |  |
| openspec/changes/format-copies/tasks.md | sha256:547e1bf4df2d5991c7a21722f82eea4495f4d92d107d9e64755236fa9234c9aa |  |
