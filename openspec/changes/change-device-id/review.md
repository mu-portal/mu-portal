---
verdict: approve
phase: plan
reviewed_at: 2026-12-31T01:52:40+00:00
head: 39f9f65c3ff50bedd9dd9d641ef9190bcf55cdd3
round: 2
next_id: 18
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
| Each device gets an id from the server, a ULID. | goal | Each device has an id that never changes; The host of the server is one device |
| The presence file and the device file name a device by its id, and each ships a migration. | goal | A device file of the format 1 moves to the format 2; A presence file of the format 2 keeps only the positions of the person; The positions of a presence file of the format 1 stay; The server copies a presence file before it moves it |
| `mu device rename <old> <new>` changes the name of a device. | goal | mu device rename changes the name of a device; A rename reaches a client that runs |
| The API gives the id of each device, and a person sees it only in `--json` output | goal | mu device list can print JSON; mu device show prints one device; WatchPresence gives the records and the positions |
| An id should not be changable. A name MUST be | goal | Each device has an id that never changes; mu device rename changes the name of a device |
| this gets simpler if device settings are stored by id, not name | goal | The settings of a device are found by its id; The layer files of a client |
| there must be cli and in game CRUD for devices, pairing as well eventually | goal | mu device list shows the devices; mu device show prints one device; mu device rename changes the name of a device; mu device edit opens the settings in an editor; mu device edit saves the text of the editor; mu device revoke removes a device |
| a client that connects via the server socket is on the same host as the server and thus is the same device even if there were multiple clients that did so | goal | The host of the server is one device; The connection identifies the device of a report |
| any owner scope device must be able to revoke | goal | A device with the scope owner manages the devices; The calls about the devices need the scope owner |
| What I don't want to be stuck with is legacy tech debt for something that hasn't even really taken any adoption | goal | mu client takes no device name; A settings file with a name that is no id is not used |
| Each device gets an id from the server, a ULID that never changes. The device file, the presence file and the API name a device by it. | what-changes | Each device has an id that never changes; A device file of the format 1 moves to the format 2; A presence file of the format 2 keeps only the positions of the person; WatchPresence gives the records and the positions; mu device list can print JSON |
| The host of the server is one device. Each client on the server socket is a client of that device. The server knows a paired device from its key. So no client says which device it is. | what-changes | The host of the server is one device; The client names itself to the server; The connection identifies the device of a report; A device is attached while a client reports; The core reports its presence; A client on the host works with no device file; The span of a report ends early; The telemetry holds no presence; The tab of a world marks unseen news; GetClientConfig resolves one client; SaveLayout writes a layout file; SaveLayout with a key sets the entry of a world; UseLayout sets the layout of a device; UseLayout refuses what it cannot apply; EditLayout changes one line of a layout; EditLayout refuses what it cannot save; UseLayout can set the layout of one world; EditLayout of a built-in layout can name a world |
| **BREAKING**: `mu client --device` and the variable `MU_DEVICE` go. `mu join --device` stays, for the name at the pairing. `mu config show --device` stays, for the device to look at. | what-changes | mu client takes no device name; The client names itself to the server; The name of a paired device; mu config show can show another device; mu config show prints one client configuration; mu layout reaches only a private socket |
| The name of a device is in one place, the device file. No two devices have the same name, the host included. | what-changes | Each name belongs to one device; The form of a device name; The name of the host; The name of a paired device; The name of the server in the link |
| **BREAKING**: the settings of a device are in `clients/devices/<id>.toml`. A rename changes no file. A file with the name of a device stays in place, and a notice names its new path. | what-changes | The settings of a device are found by its id; A settings file with a name that is no id is not used; mu device rename changes the name of a device; The fields of a client layer; The table keys.modal binds the keys of a modal; The table keys.completion binds the keys of the completion menu; The table keys.arrange binds the keys of arrange mode; A wheel name binds a step of the mouse wheel; A key of the keys table can be a key sequence; A bad key sequence makes its layer bad; A key is not both a binding and the start of a sequence; The step command-names rewrites old entry names; The table seen sets when a line counts as seen; The field game-blink sets the blink of game text; The table time-dividers turns each kind of time divider off; A binding gives its entry an argument; The step key-arguments rewrites the old values; The table keys.confirm binds the keys of the confirm box; At most one output is the main output; The client draws the layout of the current world; A notice has a level; A warning or an error shows in the alert bar; A list of segments replaces the earlier list; The theme table sets each field of a style; The server checks every client layer at start; The layer files of a client; Client layers merge from global to device; A bad layer is skipped as a whole; GetClientConfig resolves one client; The revision of a client configuration; The server keeps and writes the result of a reload; An attached client gets a new configuration; A client gets the notices of its bad layers at attach; The layout files; The layout field names the layout in use; SaveLayout writes a layout file; A write checks first, and keeps links and permissions; SaveLayout with a key sets the entry of a world; UseLayout sets the layout of a device; UseLayout refuses what it cannot apply; An attached client gets a saved layout; The world layouts table names a layout for a world; UseLayout can set the layout of one world; mu config reload applies the directory; A save names the version that it started from; An edit replaces another layout only on request; A step of the configuration finds an old form by the content of a file; A failed run puts back each file that it changed; The check of the configuration reports each bad file and each old form; Each finished change saves the layout; A failed save puts the layout of the server back; The layout commands choose and name a layout; The name of a layout saved from a built-in layout; The layout-use-world and layout-forget commands set the layout of one world; A change of an older layout is not saved; A new layout with a taken name waits for a confirmation; Before the warning, a choice counts and a save does not; A rename gives the layout entries the new key; A rename writes the new name into the key bindings |
| New verbs: `mu device show`, `mu device rename` and `mu device edit`. `mu device list` gets the flag `--json`. | what-changes | mu device show prints one device; mu device rename changes the name of a device; A rename reaches a client that runs; mu device edit opens the settings in an editor; mu device edit saves the text of the editor; mu device edit loses no text; mu device list can print JSON; mu device list shows the devices; A line of mu device list shows the presence |
| **BREAKING**: `mu device forget` goes, because old host names no longer make devices. | what-changes | The host of the server is one device; The calls about the devices need the scope owner; mu device list shows the devices |
| A paired device with the scope `owner` can list, show, rename, edit and revoke devices. Only the host can pair a device. | what-changes | A device with the scope owner manages the devices; The calls about the devices need the scope owner; The calls that only the host can make; A joined server needs no socket; The verbs of the host refuse a joined server |
| `mu device revoke` also deletes the settings of the device. A device cannot revoke itself. | what-changes | mu device revoke asks first and deletes the settings; What a revoke refuses; mu device revoke removes a device; A revoke leaves no copy of the device file; A revoke removes the record of the device; A revoked device leaves no copy of the presence file |
| The device file and the presence file each move to a new format with a migration. The presence file keeps the read positions of the person, and it drops the old records of the devices. | what-changes | A device file of the format 1 moves to the format 2; A device file that the server cannot use; A presence file of the format 2 keeps only the positions of the person; The positions of a presence file of the format 1 stay; The presence file names a world by its id; The server copies a presence file before it moves it |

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
| 1 | plan | pass | 744bd4e3f21802fe22c27baa6eb77f2e5b333c0a | bfb7f04a3a914720b6755d78f35a34810b8e44469b8c035bd003fbfd007f0386 | e03907288f62 | changes-requested | 17 | 0 | 0 | 0 |  |
| 2 | plan | check | 39f9f65c3ff50bedd9dd9d641ef9190bcf55cdd3 | 5fcc6cebffa41c4e8a429d57468fa2ed64608361e10baeba8695990b48fcebad | 0fef97780d9a | approve | 0 | 0 | 0 | 0 |  |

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
| R-1 | 1 | 1 | blocker | deviates-design | unmet-requirement | ["artifact",["specs/device-pairing/spec.md","Scenario: A host name that is no device name"],"**WHEN** the user runs `mu pair` and accepts the offered name"] | fixed | 463271e84b30ef745deaaadc7241761f183f693d | 1 |  | scope? in-change 0.60; severity? should-fix 0.69 | With an invalid host name, first_name of D2 gives `host` for the link, so the server never lacks a name and mu pair never offers one. Today the offer starts only when the server refuses a pairing with no name. |
| R-2 | 1 | 1 | blocker | in-change | drift | ["artifact",["specs/device-management/spec.md","Requirement: Each device has an id that never changes"],"The server SHALL give each device an id, a ULID as text of 26 upper-case characters."] | fixed | 463271e84b30ef745deaaadc7241761f183f693d | 1 |  |  | DeviceId adds a third copy of the strict ULID text rule that WorldId::parse and mu-drafts parse_id already hold. The Reuse row names the lenient use in presence/store.rs and neither copy. |
| R-3 | 1 | 1 | should-fix | in-change | next-change | ["path","openspec/specs/device-pairing/spec.md",227] | fixed | 463271e84b30ef745deaaadc7241761f183f693d | 1 |  | severity? blocker 0.73 | The first client on the host now makes the device file, but the unchanged requirement of device-pairing still says that the server makes it at the first pairing. After the archive the spec contradicts D2 and choice C21. |
| R-4 | 1 | 1 | should-fix | in-change | unmet-requirement | ["artifact",["design.md","Invariants"],"I4: No settings file of a revoked device stays, unless its delete failed and the answer names it."] | fixed | 463271e84b30ef745deaaadc7241761f183f693d | 1 |  |  | I4 names the store as the enforcement point, but only SaveDeviceSettings asks whether the device still exists. A layout call of the revoked device that enters the write queue after the delete makes its settings file again. |
| R-5 | 1 | 1 | should-fix | in-change | false-test | ["artifact",["tasks.md","Scenario tests"],"\| A revoked device leaves no copy of the presence file: A copy that the server cannot delete \| `a_revoke_with_a_copy_that_stays` \|"] | fixed | 463271e84b30ef745deaaadc7241761f183f693d | 1 |  |  | The table names a_revoke_with_a_copy_that_stays for a copy of the presence file. The test with that name checks a copy of the device file, and asserts neither the presence rows nor the one warning in the log. |
| R-6 | 1 | 1 | should-fix | in-change | unmet-requirement | ["artifact",["specs/device-management/spec.md","Requirement: mu device revoke asks first and deletes the settings"],"IF the server cannot delete the file, THEN the revoke SHALL still take effect, and the verb SHALL exit with status 1 and name the file."] | fixed | 463271e84b30ef745deaaadc7241761f183f693d | 1 |  |  | The requirement gives a result for a settings file that the server cannot delete, and no scenario and no planned test reaches that failure. |
| R-7 | 1 | 1 | should-fix | in-change | unmet-requirement | ["artifact",["specs/device-management/spec.md","Requirement: mu device edit loses no text"],"IF the editor ends with another status than 0, THEN the verb SHALL send nothing and exit with status 1."] | fixed | 463271e84b30ef745deaaadc7241761f183f693d | 1 |  |  | No scenario and no planned test ends the editor with a status other than 0, so a verb that saves the text after a failed editor passes each test. |
| R-8 | 1 | 1 | should-fix | in-change | unmet-requirement | ["artifact",["specs/device-management/spec.md","Requirement: The host of the server is one device"],"No other call SHALL make the host a device."] | fixed | 463271e84b30ef745deaaadc7241761f183f693d | 1 |  |  | No planned test checks that a call that writes no settings leaves the host out of the list. The one negative test runs mu world list, but the edge is a refused UseLayout, or an EditLayout of a player layout. |
| R-9 | 1 | 1 | should-fix | in-change | unmet-requirement | ["artifact",["specs/device-management/spec.md","Requirement: The name of the host"],"IF that is no valid device name, THEN it SHALL be `host`."] | fixed | 463271e84b30ef745deaaadc7241761f183f693d | 1 |  |  | The two edges of first_name have no test: a host name that is no valid device name, which gives host, and a taken name of 64 characters, which must lose its end for the number. |
| R-10 | 1 | 1 | should-fix | in-change | unmet-requirement | ["artifact",["design.md","D2: The host becomes a device at its first use"],"In both cases a name of a paired device is refused with `failed_precondition`."] | fixed | 463271e84b30ef745deaaadc7241761f183f693d | 1 |  |  | mu pair --device with the name of a paired device must fail, but no scenario and no planned test gives it a taken name. Before the host is a device, the name goes into server.name, where the UNIQUE rule of the table does not hold it. |
| R-11 | 1 | 1 | should-fix | in-change | unmet-requirement | ["artifact",["specs/device-management/spec.md","Requirement: A settings file with a name that is no id is not used"],"IF the name is an id that no device has, THEN the server SHALL do the same with a notice that says that no device has it."] | fixed | 463271e84b30ef745deaaadc7241761f183f693d | 1 |  |  | The notice for a settings file whose id no device has is a requirement of its own. No scenario and no planned test puts such a file in place. |
| R-12 | 1 | 1 | should-fix | in-change | false-test | ["artifact",["tasks.md","3. The settings by id"],"Covers: mu device edit loses no text; mu device revoke asks first and deletes the settings"] | fixed | 463271e84b30ef745deaaadc7241761f183f693d | 1 |  |  | Task 3.3 covers two requirements whose THEN steps are the exit status, stdout and stderr of mu device edit and mu device revoke. Its verification runs only mu-server tests, and tasks 4.2 and 4.3, which build the verbs, do not cover them. |
| R-13 | 1 | 1 | should-fix | in-change | unmet-requirement | ["artifact",["proposal.md","What Changes"],"**BREAKING**: `mu device forget` goes, because old host names no longer make devices."] | fixed | 463271e84b30ef745deaaadc7241761f183f693d | 1 |  |  | The proposal marks the end of mu device forget as BREAKING. The deltas remove its three requirements, and no scenario proves that the verb is gone. |
| R-14 | 1 | 1 | should-fix | in-change | drift | ["artifact",["design.md","D2: The host becomes a device at its first use"],"While a device has that name, it adds `-2`, `-3` and so on. A name of 64 characters loses its end, so that the number fits."] | fixed | 463271e84b30ef745deaaadc7241761f183f693d | 1 |  |  | first_name writes again the rule of the import's part(): add -2, -3 until the name is free, and cut the base so the number fits. Reuse does not name it. |
| R-15 | 1 | 1 | suggestion | in-change |  | ["artifact",["design.md","D6: The store finds the settings by the id"],"\| a name that is no id, and no device has it \| the path, and that the server does not use it \|"] | fixed | 463271e84b30ef745deaaadc7241761f183f693d | 1 |  | severity? should-fix 0.80 | At the first start after the upgrade the host has no row yet, so the notice about its old settings file names no new path. The path shows only after a client ran and a reload or restart followed, and no artifact says so. |
| R-16 | 1 | 1 | suggestion | in-change |  | ["artifact",["design.md","D7: The settings have a read, a save and a delete"],"It asks the registry whether the device still exists, and then writes with `write::write_whole`"] | fixed | 463271e84b30ef745deaaadc7241761f183f693d | 1 |  |  | Only SaveDeviceSettings asks the registry whether the device exists. A SaveLayout, EditLayout or UseLayout of the revoked device that waits in the write queue behind the delete makes its settings file again, against invariant I4. |
| R-17 | 1 | 1 | suggestion | in-change |  | ["artifact",["design.md","Risks / Trade-offs"],"Accepted in the exploration. The guide Devices says it."] | fixed | 463271e84b30ef745deaaadc7241761f183f693d | 1 |  |  | The risk of the forwarded socket relies on a sentence in the guide Devices, and no task asks for that sentence. |

## Reviewed files

| path | content | patch |
|---|---|---|
| openspec/changes/change-device-id/.openspec.yaml | e9f02328c8e2314e5fd762f6840dc7c3f3e58e4c |  |
| openspec/changes/change-device-id/clarify.md | afcd967f7cc14b7da6a2e1ded1995a0c8fbfa556 |  |
| openspec/changes/change-device-id/design.md | df93dfd2a509e93cedd6ff4461f1fd199984a5e4 |  |
| openspec/changes/change-device-id/explore.md | e3b5986e09d4c76289b01e113d76610cf44a5e97 |  |
| openspec/changes/change-device-id/proposal.md | 447a0804c22f0ac54f2088d15829288fe1b73f98 |  |
| openspec/changes/change-device-id/specs/api-access/spec.md | e8d4c363a3f0b86990fb9b7b3afe19fb5d4142c3 |  |
| openspec/changes/change-device-id/specs/client-bootstrap/spec.md | cbf8b87e7925543e19c367eaddf44a4642ebef20 |  |
| openspec/changes/change-device-id/specs/client-config/spec.md | 012e89265cff6cc78f9012364fd0a24b861df06a |  |
| openspec/changes/change-device-id/specs/client-layout/spec.md | 141f675b2512f19d8056d4adaa21820719f5305a |  |
| openspec/changes/change-device-id/specs/client-model/spec.md | eaecbb117c8fd60c2ee3d448e5e10e64d7e9436c |  |
| openspec/changes/change-device-id/specs/client-notices/spec.md | 866ef7d8a2661d7207a99ba7c907222aef5f4276 |  |
| openspec/changes/change-device-id/specs/client-statusline/spec.md | 3cd1e331cbedb002cdd8d5994e92e01736958788 |  |
| openspec/changes/change-device-id/specs/client-theme/spec.md | 76af38fb0c395e300b894274dc966e06b3d4b00f |  |
| openspec/changes/change-device-id/specs/config-store/spec.md | 2c9cc3b0210113a8caabb0792c08c771ec3b79a4 |  |
| openspec/changes/change-device-id/specs/data-migration/spec.md | 7d7c7d04eee6909cd83f7abbb0421d82cc939fca |  |
| openspec/changes/change-device-id/specs/device-management/spec.md | 9af6c50b9b9df17ca13f72b60ef3f7c03e0c5ffa |  |
| openspec/changes/change-device-id/specs/device-pairing/spec.md | 1b187bd1930953daae87318c55c45315387fb9cb |  |
| openspec/changes/change-device-id/specs/device-presence/spec.md | d197271470d1c9820853ff46fb28055f67c0b050 |  |
| openspec/changes/change-device-id/specs/installation-doctor/spec.md | eeb3443fd5bf0c710c534d69c1992c48325e65c1 |  |
| openspec/changes/change-device-id/specs/layout-editing/spec.md | 1ef51bbc008cf0b7095cb5d8ff503c00bbf7a6df |  |
| openspec/changes/change-device-id/specs/server-process/spec.md | 4a414dd409ee3dcae0b998e667980eb6e5bcc535 |  |
| openspec/changes/change-device-id/specs/telemetry/spec.md | f967e8a3f92c3bf90346c59684fa9fb00f93f8eb |  |
| openspec/changes/change-device-id/specs/terminal-client/spec.md | 92122c2208255c3bdf8e8dd3bd65c751a9ab223f |  |
| openspec/changes/change-device-id/specs/world-rename/spec.md | 111db41451a6dfa5803fb75796b0889a81026763 |  |
| openspec/changes/change-device-id/tasks.md | sha256:f19465140577f390d28bd45b295982b26fe3999f58f5457c3e3c44daffb0b15a |  |
