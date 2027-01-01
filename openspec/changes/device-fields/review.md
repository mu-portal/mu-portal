---
verdict: approve
phase: plan
reviewed_at: 2027-01-01T21:03:30+00:00
head: df3b276e27775811e08d40f0810e9851a4134f9e
round: 2
next_id: 17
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
| A person or a program reads one setting of a device or of a surface with one command and one call of the server: mu device get and mu surface get | goal | The settings verbs take a name and the path of a field; get prints the value in effect; get says that a field has no value; get prints the source with --json; get takes the OS and the kind of the client; The settings verbs find a key by its meaning; The settings verbs need the scope owner |
| A person or a program sets one setting of a device or of a surface with one command and one call of the server: mu device set and mu surface set | goal | The settings verbs take a name and the path of a field; set writes one field and keeps the rest; A value is a text with no quotes; The settings verbs find a key by its meaning; The settings verbs write only good settings; set names each surface that keeps its own value; A change of nothing is no error; Two changes at the same time both stay; The settings verbs need the scope owner |
| A person or a program removes one setting of a device or of a surface with one command and one call of the server: mu device unset and mu surface unset | goal | The settings verbs take a name and the path of a field; unset removes one field and keeps the rest; The settings verbs find a key by its meaning; A change of nothing is no error; Two changes at the same time both stay; The settings verbs need the scope owner |
| Each comment and each other setting stays. | goal | set writes one field and keeps the rest; unset removes one field and keeps the rest |
| `mu device get <name> <field>` prints the value that is in effect for a device. | what-changes | The settings verbs take a name and the path of a field; get prints the value in effect; get says that a field has no value; get prints the source with --json; get takes the OS and the kind of the client; The settings verbs find a key by its meaning |
| `mu device set <name> <field> <value>` writes one field to the settings of a device. | what-changes | The settings verbs take a name and the path of a field; set writes one field and keeps the rest; A value is a text with no quotes; The settings verbs find a key by its meaning; set names each surface that keeps its own value; A change of nothing is no error |
| `mu device unset <name> <field>` removes the value of a device, so the shared value applies again. | what-changes | The settings verbs take a name and the path of a field; unset removes one field and keeps the rest; The settings verbs find a key by its meaning; A change of nothing is no error |
| `mu surface get`, `set` and `unset` do the same for a surface. | what-changes | The settings verbs take a name and the path of a field; get prints the value in effect; set writes one field and keeps the rest; unset removes one field and keeps the rest |
| The server gets one call that sets or removes one field of a device, and one for a surface. It keeps each comment and each other field, and it checks the result before it writes. | what-changes | set writes one field and keeps the rest; unset removes one field and keeps the rest; The settings verbs write only good settings; Two changes at the same time both stay; The settings verbs need the scope owner |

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
| 1 | plan | pass | 61854436bcda66a7709383fb750cd256a572ac6c | d494c5e62698cbf5cf96a839a4307b4f4faf4b319477cff362e3e5a329ce6d1e | 705dc7a0cb00 | changes-requested | 16 | 0 | 0 | 0 |  |
| 2 | plan | check | df3b276e27775811e08d40f0810e9851a4134f9e | 26c499436649b6fbf5f88e09bd0ef295f23d0d9af891a3c13324e0659aaa3b99 | 67e671b68be7 | approve | 0 | 0 | 0 | 0 |  |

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
| R-1 | 1 | 1 | blocker | in-change | unmet-requirement | ["artifact",["specs/settings-fields/spec.md","Requirement: get prints the value in effect"],"It SHALL be the value of the last layer that sets the field, or else the default."] | fixed | 3ad177e3c9f71693a3ac6bd3e10318f8da8083c1 | 1 |  | severity? should-fix 0.66 | pap-1: No decision makes get print a default key. GetClientConfig carries only the bindings that a layer sets, and the client adds the default keys itself. So with no layer binding, `mu device get laptop keys.alt+right` exits with status 1, although the client runs world-next on that key.; ped-1: For a layer value that the server does not apply, get breaks its own requirement. With layout = "gone" in the settings, the reply holds the layout default with the source default. A world-layouts entry of a missing layout, and a key that clashes with a key of a later layer, are not in the reply. So get prints another value than the last layer sets, or says that no layer sets one. |
| R-2 | 1 | 1 | should-fix | in-change | unmet-requirement | ["artifact",["design.md","D4: One editor of the text keeps the comments"],"A removed entry leaves the comment lines above it, as `remove_line` does, and the header of its table."] | fixed | 3ad177e3c9f71693a3ac6bd3e10318f8da8083c1 | 1 |  |  | pap-2: `remove_line` does not keep the comment lines in place for the first plain field of a file. It puts them in the suffix of the root table, and toml_edit writes that suffix after every table. So unset of a first field `echo` moves the comment above it to the end of the file, below the last table.; ped-2: D4 keeps the comment above a removed entry as remove_line does, but that function does not work for a field at the top level. With no plain value before the entry, it puts the comment into the suffix of the table. For the root table, toml_edit prints that suffix after the last table of the file. So unset of a first field moves its comment to the end of the file, and joins it with a comment that already stands there. |
| R-3 | 1 | 1 | should-fix | in-change | unmet-requirement | ["artifact",["design.md","D4: One editor of the text keeps the comments"],"In an inline table, no comment can stand above an entry."] | fixed | 3ad177e3c9f71693a3ac6bd3e10318f8da8083c1 | 1 |  |  | pap-3: D4 says that no comment can stand above an entry of an inline table. The pinned toml_edit follows TOML 1.1 and reads line ends and comments there. An editor built on D4 drops such a comment when unset removes the entry below it.; ped-3: D4 says that no comment can stand above an entry of an inline table. The pinned toml_edit reads TOML 1.1, where an inline table can have line ends and comments. The comment is in the decor of the key, so the removal of the entry drops it, and I3 does not hold. |
| R-4 | 1 | 1 | should-fix | deviates-design | next-change | ["artifact",["proposal.md","Modified Capabilities"],"None."] | fixed | 3ad177e3c9f71693a3ac6bd3e10318f8da8083c1 | 1 |  | scope? in-change 0.91; severity? blocker 0.68 | The proposal says that no capability changes, but a requirement of the spec api-access lists each call of DeviceService and SurfaceService that needs the scope owner. The two new calls are in no row of that table, so after the archive the spec does not match the server or the call table of the access tests. |
| R-5 | 1 | 1 | should-fix | in-change | wrong-behaviour | ["artifact",["design.md","Invariants"],"I3: An edit keeps each comment of the file."] | fixed | 3ad177e3c9f71693a3ac6bd3e10318f8da8083c1 | 1 |  |  | I3 says that an edit keeps each comment, but nothing keeps the comment at the end of a line that unset removes, such as echo = "hide" # quiet. D4 and the requirement keep only the comment lines, and Not covered does not list this loss. |
| R-6 | 1 | 1 | should-fix | in-change | false-test | ["artifact",["tasks.md","2. The server"],"Verify with `cargo nextest run --locked -p mu-server -p mu-cli -E 'test(/write::/) \| binary(layout)'`."] | fixed | 3ad177e3c9f71693a3ac6bd3e10318f8da8083c1 | 1 |  |  | The command of task 2.1 does not run the tests that hold the contract of edit_field. The property test a_device_write_keeps_each_other_line is in the test binary store of mu-server. It asserts that a removal also removes a table that it empties, which D4 reverses. The command selects only write:: and the binary layout, so task 2.1 passes with that test red, and the task does not name the test. |
| R-7 | 1 | 1 | should-fix | in-change | unmet-requirement | ["artifact",["specs/settings-fields/spec.md","Requirement: A change of nothing is no error"],"or do not hold the field of `unset`, THEN the verb SHALL write nothing, print `<name>: not changed` and exit with status 0."] | fixed | 3ad177e3c9f71693a3ac6bd3e10318f8da8083c1 | 1 |  |  | No scenario and no task tests unset for a device or a surface with no settings file. The requirement says that the verb writes nothing. The one scenario for it starts with a file, and its second unset meets an empty file that exists. An implementation that writes an empty file passes each planned test. |
| R-8 | 1 | 1 | should-fix | in-change | false-test | ["artifact",["design.md","Invariants"],"I4: No write leaves settings of a device or of a surface that is gone."] | fixed | 3ad177e3c9f71693a3ac6bd3e10318f8da8083c1 | 1 |  |  | I4 covers a device and a surface that is gone, and its one test covers only a revoked device. No task tests set_field for a removed surface whose device still exists, which has its own id, path and error. |
| R-9 | 1 | 1 | should-fix | in-change | drift | ["artifact",["design.md","Reuse"],"`set_field` follows `save_settings` in `crates/mu-server/src/store/device.rs`, and takes `surfaces_that` from the same file."] | fixed | 3ad177e3c9f71693a3ac6bd3e10318f8da8083c1 | 1 |  | severity? suggestion 0.76 | set_field plans its own read, refuse-bad-layer, edit and check-layer sequence, which with_choice already does for UseLayout and layout edits. The Reuse row names save_settings, which edits nothing, and does not name with_choice. |
| R-10 | 1 | 1 | should-fix | in-change | drift | ["artifact",["design.md","D5: The verbs"],"already read the plain fields, and the new code adds the three kinds of tables."] | fixed | 3ad177e3c9f71693a3ac6bd3e10318f8da8083c1 | 1 |  |  | D5 has get add its own reads of world-layouts, theme and bindings, but render already reads all three, so the KeyContext-to-reply-list map and the source paths get a second copy. |
| R-11 | 1 | 1 | should-fix | in-change | drift | ["artifact",["design.md","D5: The verbs"],"`<name>: saved`, `<name>: not changed` and the lines `<surface> keeps its own <field>` go to stdout."] | fixed | 3ad177e3c9f71693a3ac6bd3e10318f8da8083c1 | 1 |  |  | field_verb.rs writes the lines `<name>: saved` and `<name>: not changed` again; edit_settings in editor.rs already holds both, and the design names no shared function. |
| R-12 | 1 | 1 | should-fix | in-change | drift | ["artifact",["design.md","D5: The verbs"],"and the lines `<surface> keeps its own <field>` go to stdout."] | fixed | 3ad177e3c9f71693a3ac6bd3e10318f8da8083c1 | 1 |  |  | The line `<surface> keeps its own <field>` repeats kept_lines of mu layout use, with its control-character filter, and the design does not name kept_lines. |
| R-13 | 1 | 1 | suggestion | in-change |  | ["artifact",["design.md","Context"],"`UseLayout` is its only user."] | fixed | 3ad177e3c9f71693a3ac6bd3e10318f8da8083c1 | 1 |  | severity? should-fix 0.69 | UseLayout is not the only user of edit_field. SaveLayout and EditLayout reach it through with_choice, and a property test in crates/mu-server/tests/store.rs calls it and asserts that an emptied table goes. The verify command of task 2.1 does not run that test file. |
| R-14 | 1 | 1 | suggestion | in-change |  | ["artifact",["design.md","D6: Access and telemetry"],"They need no new metric, because the metrics of the calls count them by their name."] | fixed | 3ad177e3c9f71693a3ac6bd3e10318f8da8083c1 | 1 |  |  | D6 says that the metrics of the calls count the new calls by their name. The server has no such metric: its calls give a span with the method, and the one metric with a method is the client count of calls with no answer. |
| R-15 | 1 | 1 | suggestion | in-change |  | ["artifact",["specs/settings-fields/spec.md","Requirement: get prints the value in effect"],"`get` SHALL print it in the form that `set` takes."] | fixed | 3ad177e3c9f71693a3ac6bd3e10318f8da8083c1 | 1 |  |  | get prints a value in the form that set takes, so Field::text and Field::value are a round trip over each good value. I2 tests it only for the default of each path of FIELD_PATHS, and leaves out theme colors, a leader of digits and each label. |
| R-16 | 1 | 1 | suggestion | in-change |  | ["artifact",["tasks.md","2. The server"],"a file with CRLF line ends and a file with no last line end"] | fixed | 3ad177e3c9f71693a3ac6bd3e10318f8da8083c1 | 1 |  |  | A change of one field in a file with CRLF line ends gives each line an LF line end, because toml_edit drops each CR when it writes. Task 2.1 plans a test of such a file and does not say which result is right. |

## Reviewed files

| path | content | patch |
|---|---|---|
| openspec/changes/device-fields/.openspec.yaml | ec8edf51f6074b3fb19150b45b5b71374fc9b54a |  |
| openspec/changes/device-fields/clarify.md | 5966c7f634196c4b32536e60a69e41d0905a2c74 |  |
| openspec/changes/device-fields/design.md | 30c8b5124ed1c1b8893566efc28541b75ebcf3bc |  |
| openspec/changes/device-fields/explore.md | 542d173c3d4c1a53870f205e12a4fbc866d2809f |  |
| openspec/changes/device-fields/proposal.md | 8f90c7c05ba83e1c6f108f40ef37c946dc1c0223 |  |
| openspec/changes/device-fields/specs/api-access/spec.md | f570c2e52a9630e9408007f353b1480b6e0cc48d |  |
| openspec/changes/device-fields/specs/client-config/spec.md | ae3b5c1675c2593a07eaef2f935048d1407ac90e |  |
| openspec/changes/device-fields/specs/settings-fields/spec.md | fac44411218000760143e5b4e0fa578bc37a3eb3 |  |
| openspec/changes/device-fields/tasks.md | sha256:4fe1a82e5d65b28e0cb2c036b14de9585947d8d9cad7a7e754e7c321b5f606ce |  |
