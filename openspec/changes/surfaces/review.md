---
verdict: approve
phase: plan
reviewed_at: 2026-12-31T21:35:23+00:00
head: b800457fc846bbc01a0b629125292a63e7c8e5dd
round: 2
next_id: 19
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
| Each running terminal client is a surface of its device, with an id and a name | goal | Each terminal client runs one surface of its device; The first start with a name makes the surface; The form of a surface name; Each surface has an id that never changes |
| A surface has its own layout and settings | goal | The settings of a surface come after the settings of its device; The settings of a surface are a client layer; A layout command changes only the surface that runs it |
| A surface has its own current world | goal | A surface starts with its last current world; The presence holds each surface |
| mu client opens the surface default, and mu client --surface <name> opens another one, so several terminals on one device show different screens | goal | Each terminal client runs one surface of its device; A surface runs in one client at a time; A layout command changes only the surface that runs it |
| `mu client` runs the surface `default` of its device, and `mu client --surface <name>` runs another one. The first start with a name makes the surface. | what-changes | Each terminal client runs one surface of its device; The first start with a name makes the surface; The form of a surface name; A device with the scope read has no surfaces; A client on the host needs no device file for its screen; The calls that need the scope play; The host of the server is one device; Each running client holds its own drafts; The client starts a server |
| Each surface has an id from the system, a name, settings and a last current world. A rename changes only the name. | what-changes | Each surface has an id that never changes; The form of a surface name; The settings of a surface come after the settings of its device; A surface starts with its last current world; mu surface rename changes the name of a surface |
| **BREAKING** A surface runs in one client at a time. A second `mu client` on one device ends with an error that names `--surface`. | what-changes | A surface runs in one client at a time; A surface is free when the connection of its client ends; A client that lost its surface to another client ends; A client keeps its surface after a restart of the server |
| **BREAKING** `/layout-use`, `/layout-save`, `/layout-use-world`, `/layout-forget`, `layout-next` and each save of a layout write their choice to the settings of the surface, and not to the settings of the device. | what-changes | A layout command changes only the surface that runs it; A device uses only its own surfaces; Each finished change saves the layout; A failed save puts the layout of the server back; The layout commands choose and name a layout; The name of a layout saved from a built-in layout; The layout-use-world and layout-forget commands set the layout of one world; A new layout with a taken name waits for a confirmation; The same save again replaces the layout; The output-set command changes the table of an output; The output-set command takes a list of worlds; The base name of a surface; layout-forget leaves an entry of the device; The client draws the layout of the current world; A change of the layout needs the shown layout; The next layout starts at the key press; SaveLayout writes a layout file; SaveLayout with a key sets the entry of a world; UseLayout sets the layout of a device or a surface; UseLayout refuses what it cannot apply; UseLayout can set the layout of one world |
| The settings of a surface are a new last layer of the client configuration, in `clients/surfaces/<id of the device>/<id of the surface>.toml`. | what-changes | The settings of a surface come after the settings of its device; The settings of a surface are a client layer; A settings file that no surface has is not used; The layer files of a client; Client layers merge from global to surface; GetClientConfig resolves one client; A write makes the directories that it needs; The settings of a device are found by its id; The client names itself to the server |
| A client starts with the last current world of its surface. | what-changes | A surface starts with its last current world |
| `mu surface list`, `show`, `rename`, `edit` and `remove` manage the surfaces. `<surface>` names one of this device, and `<device>#<surface>` one of another device. | what-changes | A typed name finds a surface; mu surface list shows the surfaces; mu surface list can print JSON; mu surface show prints one surface; mu surface rename changes the name of a surface; The surface default can be renamed and removed; mu surface edit opens and saves the settings; mu surface edit loses no text; mu surface remove asks first and deletes the settings; A surface that runs is not removed; A verb of a surface acts on the surface that it found; A revoke of a device deletes its surfaces; The calls about the devices and the surfaces need the scope owner |
| `mu layout use`, `mu layout forget`, the verbs that change a built-in layout, and `mu config show` take `--surface <name>`. | what-changes | A layout verb can name a surface; A layout verb without a surface names the surfaces that keep their own choice; mu config show can show a surface; A typed name finds a surface; mu layout reaches only a private socket; UseLayout can set the layout of one world; EditLayout refuses what it cannot save; EditLayout of a built-in layout can name a world; The base name of a surface |
| `WatchPresence` gives the surfaces of each device. | what-changes | The presence holds each surface; Each report names its surface; A device uses only its own surfaces; The telemetry holds no presence |
| The device file moves to the format 3, and the presence file to the format 4. Both moves keep the data. | what-changes | A device file of the format 2 gets the surfaces; A presence file of the format 3 keeps its records; A device file of the format 1 moves to the format 3; A presence file of the format 2 keeps only the positions of the person; The presence file names a world by its id; The server copies a presence file before it moves it; A value with an id that the journal does not hold goes |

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
| 1 | plan | pass | 19c2d12e86c3229486ee5c43b3cd9158a2a94f44 | ee5a5f47aa89a95ea0c77d7faa9926f9c79296f40ea0af4ea29f489cf41a5744 | b40b1b93e2ea | changes-requested | 18 | 0 | 0 | 0 |  |
| 2 | plan | check | b800457fc846bbc01a0b629125292a63e7c8e5dd | 4b2e037168e36d60896b2b2a117296c00a2ab7e97028f5fcc9d0dd46d695572b | e987927fb10c | approve | 0 | 0 | 0 | 0 |  |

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
| R-1 | 1 | 1 | blocker | in-change | unmet-requirement | ["artifact",["specs/surfaces/spec.md","Scenario: The last world comes back"],"the user switches to `beta/bryn`, quits, and starts `mu client --surface chat` again"] | fixed | b800457fc846bbc01a0b629125292a63e7c8e5dd | 1 |  | severity? should-fix 0.70 | The last current world comes only from ReportPresence, which holds a change back for up to 1 second and is dropped at a quit, so a switch followed by a quick quit is lost and the next start shows the old world. |
| R-2 | 1 | 1 | blocker | in-change | drift | ["artifact",["specs/surfaces/spec.md","Requirement: mu surface list can print JSON"],"WHERE the user gives `--json`, `mu surface list` SHALL print one JSON array in the same order."] | fixed | b800457fc846bbc01a0b629125292a63e7c8e5dd | 1 |  | severity? should-fix 0.60 | The --json output of `mu surface list` and `show` would add another copy of the pretty-JSON-plus-line-end block. mu-cli already has it three times, and D9 names no shared helper for it. |
| R-3 | 1 | 1 | should-fix | in-change | wrong-behaviour | ["artifact",["design.md","D6: The settings of a surface are the last place of the store"],"the rename of a world, `mu migrate` and `mu doctor` find the file with no code of their own"] | fixed | b800457fc846bbc01a0b629125292a63e7c8e5dd | 1 |  |  | D6 says the rename of a world needs no code of its own, but its skip of files with no owner and its check of unreadable directories know only fixed device paths. A rename would edit a settings file that no surface has, and would pass over an unreadable directory under clients/surfaces. |
| R-4 | 1 | 1 | should-fix | in-change | wrong-behaviour | ["artifact",["design.md","D3: The client opens its surface before the screen, and keeps it open"],"A client with no surface makes no report. It stays without a surface until its end."] | fixed | b800457fc846bbc01a0b629125292a63e7c8e5dd | 1 |  |  | A client that runs without a surface sends an empty surface_id, and the server takes that as the settings of the device. On the host, a client that started with a damaged device file has no surface. After a repair, which needs no restart, its /layout-use writes to the device, against I7. |
| R-5 | 1 | 1 | should-fix | in-change | unmet-requirement | ["artifact",["specs/surfaces/spec.md","Requirement: The form of a surface name"],"The name of a surface SHALL have 1 to 64 characters"] | fixed | b800457fc846bbc01a0b629125292a63e7c8e5dd | 1 |  |  | The rule of 1 to 64 characters for a surface name has no planned test at 0, 64 and 65, and a rename to a bad form has no test at all. The one test uses My Chat, which only the check of the characters refuses, and only in the client. |
| R-6 | 1 | 1 | should-fix | in-change | wrong-behaviour | ["artifact",["design.md","D9: The verbs of `mu surface` follow the verbs of `mu device`"],"They find the id in the first message of `WatchPresence`, which has the scope `read`."] | fixed | b800457fc846bbc01a0b629125292a63e7c8e5dd | 1 |  |  | mu layout --surface and mu config show --surface find the id in WatchPresence, which only gives devices that have a presence record. After a start with a presence file that is lost or that the server cannot use, a surface of the device file is in no record, so both verbs deny a surface that exists. |
| R-7 | 1 | 1 | should-fix | in-change | wrong-behaviour | ["artifact",["design.md","D2: An open stream is the lock of a surface"],"The same `client_id` does not count as another client: the new stream takes the place of the old one."] | fixed | b800457fc846bbc01a0b629125292a63e7c8e5dd | 1 |  |  | The lock treats an equal client_id as the same client, and no artifact gives the field a rule. Two clients that leave it empty then count as one client, and the second takes the surface of the first, against I2. Not covered lists only a ULID that two clients send on purpose. |
| R-8 | 1 | 1 | should-fix | in-change | false-test | ["artifact",["specs/layout-editing/spec.md","Requirement: The base name of a surface"],"`<device>-<surface>` for each other surface"] | fixed | b800457fc846bbc01a0b629125292a63e7c8e5dd | 1 |  |  | The base name <device>-<surface> can now pass 64 characters for the field layout, which a device name alone never could. No task tests 64 and 65. The test that stays uses a world entry and a device of 60 characters. save_target also checks its input as a device name, so the error would name a device. |
| R-9 | 1 | 1 | should-fix | in-change | unmet-requirement | ["artifact",["design.md","D4: The last world of a surface comes with the open"],"So a report with no current world does not change the last world of its surface."] | fixed | b800457fc846bbc01a0b629125292a63e7c8e5dd | 1 |  |  | D4 and D5 depend on the rule that a report with no current world keeps the last world of the surface. The rule is in no invariant, no task and no test. The code sets the world to none at such a report, and each client sends one until its first list ends. |
| R-10 | 1 | 1 | should-fix | in-change | unmet-requirement | ["artifact",["specs/surfaces/spec.md","Requirement: A settings file that no surface has is not used"],"has a path that is not the path of the settings of a surface that exists"] | fixed | b800457fc846bbc01a0b629125292a63e7c8e5dd | 1 |  |  | The one test for a file that no surface has uses the path chat.toml, which the form of the path already refuses. The other side has a good form: an id that no surface has, and the id of a surface under the directory of another device. Another check must find these, from the names of the surfaces, and no test passes them. |
| R-11 | 1 | 1 | should-fix | in-change | unmet-requirement | ["artifact",["specs/surfaces/spec.md","Requirement: A layout verb without a surface names the surfaces that keep their own choice"],"whose settings hold the same field or the same entry of a world"] | fixed | b800457fc846bbc01a0b629125292a63e7c8e5dd | 1 |  |  | The line about a surface that keeps its own choice must come for the same field or for the same entry of a world. The scenario and its test cover only the field layout. A kept_by that looks only at the field, or at any entry, would pass. |
| R-12 | 1 | 1 | should-fix | in-change | false-test | ["artifact",["specs/device-presence/spec.md","Requirement: A value with an id that the journal does not hold goes"],"the record of `desk` has no current world, and none of its surfaces has one"] | fixed | b800457fc846bbc01a0b629125292a63e7c8e5dd | 1 |  |  | The changed THEN of the scenario "Two clients of a device after a restore" says that no surface has a current world. The plan keeps the test and its assertion of today, which reads only the record of the device. So a restore that leaves the old id in a record of a surface passes. |
| R-13 | 1 | 1 | should-fix | in-change | unmet-requirement | ["artifact",["specs/surfaces/spec.md","Requirement: A revoke of a device deletes its surfaces"],"IF the server cannot delete a settings file, THEN the revoke SHALL still take effect"] | fixed | b800457fc846bbc01a0b629125292a63e7c8e5dd | 1 |  |  | The branch of I6 for a failed delete has no test for a surface. The spec says that the revoke still takes effect and names the file, and a device now has several settings files in a directory of its own. The two tests of I6 cover only deletes that work. |
| R-14 | 1 | 1 | should-fix | in-change | drift | ["artifact",["specs/surfaces/spec.md","Requirement: mu surface list shows the surfaces"],"A line SHALL hold `<device>#<surface>`, then `attached` or the time of the last use, and the current world."] | fixed | b800457fc846bbc01a0b629125292a63e7c8e5dd | 1 |  |  | A line of `mu surface list` needs the text `attached` or the time of the last use, the rule of the private `presence` function of device_verb.rs. D9 only says to follow that file, so the rule would be written twice. |
| R-15 | 1 | 1 | should-fix | in-change | drift | ["artifact",["design.md","D9: The verbs of `mu surface` follow the verbs of `mu device`"],"`crates/mu-cli/src/surface_verb.rs` holds `list`, `show`, `rename`, `edit` and `remove`."] | fixed | b800457fc846bbc01a0b629125292a63e7c8e5dd | 1 |  |  | `mu surface list` would repeat the column layout of `mu device list` (width of each column, padded cells, trimmed line). It is private to device_verb.rs, and D9 does not say to share it. |
| R-16 | 1 | 1 | should-fix | in-change | drift | ["artifact",["design.md","D9: The verbs of `mu surface` follow the verbs of `mu device`"],"with the same steps and the same care for a refused text as `mu device edit`"] | fixed | b800457fc846bbc01a0b629125292a63e7c8e5dd | 1 |  |  | D9 plans `mu surface edit` as the same steps as `mu device edit`: editor, the unchanged answer, save against the version, keep a refused text. editor.rs holds only the editor, so the rest of the block would be copied. |
| R-17 | 1 | 1 | should-fix | in-change | drift | ["artifact",["design.md","D9: The verbs of `mu surface` follow the verbs of `mu device`"],"Each one reads `ListSurfaces` first and finds the id one time."] | fixed | b800457fc846bbc01a0b629125292a63e7c8e5dd | 1 |  |  | D9 has two lookups for the one rule that turns a typed surface name into ids: `mu surface` reads `ListSurfaces`, while `mu layout` and `mu config show` read `WatchPresence` and `GetClientConfig`. No shared function is named. |
| R-18 | 1 | 1 | suggestion | in-change |  | ["artifact",["design.md","D5: The presence keeps a record of each surface"],"If an open finds no record of the surface or of its device, it makes one with the time of the open."] | fixed | b800457fc846bbc01a0b629125292a63e7c8e5dd | 1 |  | severity? should-fix 0.69 | D5 does not say what WatchPresence gives for a surface of the device file that has no presence record, as after a start with a presence file that the server cannot use. D9 finds the id for mu layout --surface there, so an existing surface could count as unknown. |

## Reviewed files

| path | content | patch |
|---|---|---|
| openspec/changes/surfaces/.openspec.yaml | 9b80422594c49a1aa2cbf4654878134e299256e1 |  |
| openspec/changes/surfaces/clarify.md | 9001507222b3d53d49b89cce3ce478bdf45d8544 |  |
| openspec/changes/surfaces/design.md | d3939029357502f0c8c41a35e2ab0e2da1503d72 |  |
| openspec/changes/surfaces/explore.md | 06695a1cbe1369937275773d7986865bd8ec9c25 |  |
| openspec/changes/surfaces/proposal.md | d0d94e65ab1181c7f928a9930ae1b197237216ac |  |
| openspec/changes/surfaces/specs/api-access/spec.md | fbef70b5b0272f63a2fde99032c8b09ed91337b5 |  |
| openspec/changes/surfaces/specs/client-bootstrap/spec.md | c982f212bb1190fd61df9cedceddaf7d7d2a4927 |  |
| openspec/changes/surfaces/specs/client-layout/spec.md | a8dfcb13383bfc6a0682ba19879a9a9137d7e34d |  |
| openspec/changes/surfaces/specs/client-model/spec.md | 94f5d801ec11831c43efe65aebf195ebe81efc99 |  |
| openspec/changes/surfaces/specs/config-store/spec.md | fecdb36df53fe26a9b8882aafd7ffc4470edac53 |  |
| openspec/changes/surfaces/specs/device-management/spec.md | 8e089e222b6c899785d571f8ec71c5db0204d782 |  |
| openspec/changes/surfaces/specs/device-presence/spec.md | a9e0f70888e09ccebd82b49b5ae2fc4366f0dfbd |  |
| openspec/changes/surfaces/specs/editor-drafts/spec.md | 19209fecdb0af1f95dd964ab6800e6d8249adcd4 |  |
| openspec/changes/surfaces/specs/layout-editing/spec.md | fb4d20d312f0ffc47802ea58f9e5e3d48d2dad55 |  |
| openspec/changes/surfaces/specs/server-process/spec.md | 3c6c7c15c96dcdaa1a0c338551bb35ca3b40e5ae |  |
| openspec/changes/surfaces/specs/surfaces/spec.md | ca6f54ac2c3ed9b5e8c4d2f47ff4a2221a2c35de |  |
| openspec/changes/surfaces/specs/telemetry/spec.md | 6a913d9f0c2be88a9bf47742127cd0341383339e |  |
| openspec/changes/surfaces/tasks.md | sha256:d97a90d8acb5785dbd6af35c273ffc391466922b11729c87c94c436ad6613b29 |  |
