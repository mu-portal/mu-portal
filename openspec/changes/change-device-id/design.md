# Design

## Context

See proposal.md for the reason. The facts of the code that shape the approach:

- `crates/mu-server/src/devices/registry.rs` holds the device file `<journal>.devices` under one lock. A paired device is found by the hash of its key. The host has no row. Only the name for the link of `mu pair` is stored, in `server.name`.
- `crates/mu-server/src/access.rs` gives each connection a caller. The caller of a paired device holds the name from the start of the connection.
- `crates/mu-server/src/presence.rs` keys a record by the device name for a client on the host, and by the hash of the key for a paired device.
- `crates/mu-server/src/store.rs` finds the settings of a device by the name that the request holds.
- `mu server start` can keep its journal in memory. It then has no device file.

## Goals / Non-Goals

**Goals:**

- One place holds the name of a device, and each other place holds the id.
- The server finds the device from the connection alone.

**Non-Goals:**

- A place for the settings or the record of a surface. Issue #751 adds it.
- A client command or a pane for the devices. Issue #1163 adds them.

## Decisions

### D1: One table holds the host and the paired devices

The format 2 of the device file has one table `devices`:

| Column | Type | Rule |
|---|---|---|
| `id` | TEXT | primary key, 26 characters |
| `name` | TEXT | not null, unique |
| `host` | INTEGER | unique, 1 for the host and null for a paired device |
| `key_hash` | BLOB | unique, null for the host |
| `kind`, `public_key`, `scope`, `paired_ms` | as today | null for the host |

A `CHECK` makes sure that a row is either the host or has a key. SQLite then refuses a second host and a second use of a name, whatever the code does. The code reads each column by its name.

`DeviceId` is a new type around `mu_core::Ulid`, so that no code takes the id of a world for the id of a device. Its text form is the only form of the API, of the presence file and of the path of the settings. It takes only the 26 upper-case characters that it writes, because `Ulid` also reads lower case.

`WorldId::parse` and the drafts each hold that strict check today. It moves to one function, `written_ulid` in `crates/mu-proto/src/lib.rs`, because the text of an id is a rule of the API. `mu-server` and `mu-client` already depend on `mu-proto`, and `mu-client` gives the function to `mu-drafts`. So no crate of the workspace gets a new edge. Only `mu-proto` gets the crate `ulid`, which the workspace already has, and its row in `workspace_boundary.rs`.

The alternative was a column `host_id` beside `server.name`. Two tables would then hold names, and only code would keep them apart.

A pairing with a known key keeps the row and its id, as the `ON CONFLICT (key_hash)` of today does.

### D2: The host becomes a device at its first use

`Registry::host_or_new` gives the row of the host, and makes it if it is missing. Only these callers use it: the first report of `ReportPresence` on the Unix socket, and a call of `SaveLayout`, `EditLayout` or `UseLayout` on the socket that writes the settings of its device. A layout call makes the row only after each check of the write passed, so a refused call and a call that writes no settings make no device. Each other call uses `Registry::host`, which makes nothing.

The first name comes from one function, `first_name`. It takes `server.name`, else the host name in lowercase, else `host`. While a device has that name, it adds `-2`, `-3` and so on. A name of 64 characters loses its end, so that the number fits. The importer of worlds counts in the same way, so both use one function `free_name` in `crates/mu-config/src/names.rs`.

The link of `mu pair` uses the same name before the host is a device, so the link and the later name agree. It does not use the last step, `host`. If the server has no `server.name` and the host name is no valid device name, `OpenPairing` with no name is refused with `invalid_argument`, as today. `mu pair` then offers a name, and the server keeps the accepted name in `server.name`.

`mu-cli` gives the host name to `Devices` at the start of the server, because `mu-server` reads nothing of the machine for it. A test gives another name in the same way.

`mu pair --device <name>` renames the host if it is a device. Otherwise it sets `server.name`. In both cases a name of a paired device is refused with `failed_precondition`. The field `keep_name` of `OpenPairingRequest` goes, because each given name is kept.

With a journal in memory, the registry holds the same tables in a SQLite database in memory. The host then has an id for one run of the server. A pairing still needs a journal file. If the device file cannot be read, the presence uses an id that this run made, so a client on the host still reports. No row holds that id, so no list shows it, and the next start with a good file drops its record.

The host alone starts no iroh. `Registry::devices` still gives only the paired devices, and `Status` and the task of the endpoint use that.

### D3: The caller of a connection holds the id and the current name

The caller of a paired device holds its `DeviceId` and a `watch::Receiver` of its name. The registry keeps the sender beside the open connection. A rename sends the new name, so the span field `mu.device` and each refusal show it, and no connection closes. The scope still stays for the life of the connection.

The alternative was a read of the device file for each call. It costs a query for each call and fails with a damaged file.

### D4: The pairing calls get a service of their own

The access rules work on a service, not on a call. So `OpenPairing` and `AnswerPairing` move to `mu.v1.PairingService`, which keeps the rule for the Unix socket. `mu.v1.DeviceService` moves to the rule of the scope `owner`. The policy keeps its form, with no rule for a single call and no `forbid`.

The changes of the messages:

| Message | Change |
|---|---|
| `GetClientConfigRequest` | `device` is empty for the device of the caller. Else it is the name of the device to show |
| `GetClientConfigResponse`, `WatchConfigResponse` | new field `device_name`, the name of the device of the caller |
| `SaveLayoutRequest` | `device` goes, and the new `for_device` says whether the device of the caller uses the layout |
| `EditLayoutRequest`, `UseLayoutRequest` | `device` goes |
| `ReportPresenceRequest` | `device` goes |
| `Device` | new fields `id` and `has_settings` |
| `PresenceRecord` | new field `id` |
| `RenameDevice`, `GetDeviceSettings`, `SaveDeviceSettings` | new calls, which name a device by its id |
| `RevokeDeviceRequest` | `name` goes, and the new `id` names the device |
| `ForgetDevices` | goes |

Each field that goes becomes `reserved`, with its number and its name.

### D5: One signal tells of each change of the devices

`Registry.paired` becomes `Registry.changed`. It fires after a pairing, a rename, a revoke and the first use of the host. `WatchPresence` already waits for it. `WatchConfig` waits for it too, and sends the name of the device of its caller. `mu-client` turns that field into an event beside `StoreHash`, and `mu-model` puts it into the state. So the name of the next saved layout is right with no restart and no new read of the configuration.

Before the host is a device, `device_name` is the name of `first_name`.

### D6: The store finds the settings by the id

`ClientPart::resolve` takes an optional `DeviceId` in the place of the name. The path of the layer is `clients/devices/<id>.toml`. The check of a name in `clients/devices/` takes a `DeviceId`.

The store gets a function that gives the names of the devices by their ids, as it gets `server_check` today. It gives none if the device file cannot be read. The store uses it only for the text of a notice:

| File in `clients/devices/` | Notice |
|---|---|
| a bad layer of a known device | the path, the name and the reason |
| a name that is no id, and a device has the name | the path, and the new path `clients/devices/<id>.toml` |
| a name that is no id, and no device has it | the path, and that the server does not use it |
| an id that no device has | the path, and that no device has the id |

`mu doctor` runs with no server and gives no names. It reports a name that is no id, and it says nothing about an id. A notice about an id needs a readable device file for the same reason.

A caller with an unknown name in `GetClientConfig` gets the configuration with no layer of a device and one more notice, which `mu config show` prints to stderr as it does today.

### D7: The settings have a read, a save and a delete

All three run in the write queue of the store, `Store::write`, so no two of them overlap.

- `GetDeviceSettings` reads the file from the disk, also a bad layer, so that a person can repair it. It gives the text and its version, or neither for no file. A file that is not regular or not UTF-8 is an error that names it.
- `SaveDeviceSettings` holds the text and the version that it started from, with an empty version for no file. It refuses another version, and a text that is no good layer. It writes with `write::write_whole`, which keeps a link and the permissions. The reload that follows each write applies it.
- The delete is a part of the revoke. It removes the file or the link, and never the target of a link.

Each write of a settings file asks the registry in the write queue whether the device still exists, and it does so before it writes any file. This covers `SaveDeviceSettings`, `SaveLayout`, `EditLayout` and `UseLayout`. An unknown id is refused with `not_found`. The row goes before the delete enters the queue. So a write that waits behind the delete is refused, and a write before it is deleted.

`LayoutVersion` becomes `FileVersion`, because the version of the settings is the same hash of the bytes.

### D8: A rename and a revoke run under the lock of the registry

Each call about one device takes its id. A name can move to another device between two calls, so a device with the scope `owner` could turn a revoke by name away from itself. A text that is no id is `invalid_argument`.

A rename checks the new name and updates the row in one hold of the lock. An unknown id is `not_found`, a name in use is `already_exists`, and a bad name is `invalid_argument`.

A revoke refuses the host and the device of the caller before it changes anything. It then keeps the order of today: the copies, the row, the record of the presence, the connections. The delete of the settings comes after the row. If the server stops between the two, the file stays, and the next start gives a notice that no device has the id. The other order could take the settings of a device that stays paired.

`mu pair --device` renames the host after the endpoint runs, so a pairing that does not open leaves the name. A pairing checks its name again when it stores the device, because a rename can take the name while the person answers.

The whole revoke runs in a task of its own, so a caller that goes away does not stop the delete.

The lock of the registry is never held while a call waits for the write queue. A holder of the queue can take the lock of the registry for one read, or to make the row of the host. So the two cannot wait for each other.

### D9: The verbs of `mu device` follow the verbs of `mu world`

`mu device` takes the server from `server_of`, as `mu world` does, so it works on a joined server. With no URL, it uses the only joined server, or else the default socket.

`show`, `rename`, `edit` and `revoke` read the list first, and find the id of the name one time. Each later call of the verb sends that id. `revoke` knows an unknown name, the host and `has_settings` before it asks. The server refuses the device of the caller, because the verb does not know which device it runs on. That refusal comes after the question.

`mu device edit` does these steps:

1. It finds the id of the device, and gets the text and its version.
2. It writes the text to a new file with the mode 0600 in the temporary directory, with the end `.toml`.
3. It runs `sh -c '<editor> "$1"' mu <file>`, so that `VISUAL="code --wait"` works, as Git runs its editor. An empty variable counts as unset.
4. It reads the file again by its path, because an editor can replace the file.
5. It saves, or says `not changed`.

The file goes after a save and after no change. In each other case, a text that differs from the start stays, and stderr names the file. This also covers an editor that ended with another status and a server that is gone.

### D10: The presence file of the format 3 names a device by its id

The tables stay. `kind` is `person` or `device`, and `key` is the text of the `DeviceId`. The migration is SQL alone:

- It deletes each row of `records`.
- It deletes each row of `positions` that is not of the person.

`Key` goes, and `DeviceId` takes its place in the memory. At the start, the server drops each record whose id is in no row of the device file, as it does today by the hash.

### D11: The device flag stays only where a person names a device

`BootstrapArgs` loses `--device`, and `bootstrap.rs` loses `MU_DEVICE`. `mu config show` gets a flag `--device` of its own, `mu join` keeps its flag, and `mu pair` keeps its flag. `mu join` with no flag uses the host name in lowercase, or an offer, as today.

### D12: A test names its host through the device file

A test on the built binary cannot set the host name of the machine, and `MU_DEVICE` goes. So the helper `host_device` in `crates/mu-cli/tests/support/mod.rs` writes the row of the host into the device file before the server starts, through the public `DeviceFile`. It gives the id. A test that checks the name or the settings of the host uses it. No new variable for tests enters the product. A test of the first name gives `Devices` a host name in `crates/mu-server/tests/devices.rs`.

## Migration Plan

The two files each move at the first start of the new build. No downgrade is supported.

1. `<journal>.devices` moves from the format 1 to the format 2. Each paired device keeps its values and gets a new id. The keys, the port and `server.name` stay. No value is lost.
2. `<journal>.presence` moves from the format 1 or 2 to the format 3. The positions of the person stay. The records and the positions of the devices go, as the owner decided.
3. `rusqlite_migration` runs both. The device file needs a hook, `M::up_with_hook`, because SQL cannot make a ULID.
4. `private_file` keeps the copies `<journal>.devices.format-1` and `<journal>.presence.format-<n>` with no new code. The journal does not change, so it needs no copy.
5. Tests open `devices-format-1.db`, `presence-format-1.db` and a new `presence-format-2.db`, which the build of `origin/main` writes.

The settings files have no migration. A notice names the new path, and the person moves the file. At the first start of the new build the host is no device yet, so the notice about its old file names no new path. The person runs `mu client` one time and then `mu config reload`, which gives the new path. The owner accepted this exception on 2026-12-30.

## Risks / Trade-offs

- [A person does not see the notice and finds the settings gone] → The notice comes at each start and each reload, and `mu doctor` reports the file. The change note says it first.
- [The sweep over about 60 tests hides a lost check] → Each test keeps its name and its assertion. Only the way to name the device changes. A test goes only with its requirement.
- [A forwarded socket makes another machine the host] → Accepted in the exploration. The guide Devices says it.
- [Another lane changes `client-layout` or `layout-editing` first] → The deltas there change only paths and flags. Before the push, read `openspec/changes/` on `origin/main` again.

## Requirement map

| Requirement | Decision |
|---|---|
| The calls about the devices need the scope owner | D4 |
| The calls that only the host can make | D4 |
| The client names itself to the server | D9, D11 |
| A joined server needs no socket | D9, D11 |
| The fields of a client layer | D6, D12 |
| The table keys.modal binds the keys of a modal | D6, D12 |
| The table keys.completion binds the keys of the completion menu | D6, D12 |
| The table keys.arrange binds the keys of arrange mode | D6, D12 |
| A wheel name binds a step of the mouse wheel | D6, D12 |
| A key of the keys table can be a key sequence | D6, D12 |
| A bad key sequence makes its layer bad | D6, D12 |
| A key is not both a binding and the start of a sequence | D6, D12 |
| The step command-names rewrites old entry names | D6, D12 |
| The table seen sets when a line counts as seen | D6, D12 |
| The field game-blink sets the blink of game text | D6, D12 |
| The table time-dividers turns each kind of time divider off | D6, D12 |
| A binding gives its entry an argument | D6, D12 |
| The step key-arguments rewrites the old values | D6, D12 |
| The table keys.confirm binds the keys of the confirm box | D6, D12 |
| At most one output is the main output | D6, D12 |
| The client draws the layout of the current world | D6, D12 |
| The core reports its presence | D4, D5 |
| A notice has a level | D6, D12 |
| A warning or an error shows in the alert bar | D6, D12 |
| A list of segments replaces the earlier list | D6, D12 |
| The theme table sets each field of a style | D6, D12 |
| The server checks every client layer at start | D4, D6 |
| The layer files of a client | D4, D6 |
| Client layers merge from global to device | D4, D6 |
| A bad layer is skipped as a whole | D4, D6 |
| GetClientConfig resolves one client | D4, D6 |
| The revision of a client configuration | D4, D6 |
| mu config show prints one client configuration | D6, D11 |
| The server keeps and writes the result of a reload | D4, D6 |
| An attached client gets a new configuration | D4, D6 |
| A client gets the notices of its bad layers at attach | D4, D6 |
| The layout files | D4, D6 |
| The layout field names the layout in use | D4, D6 |
| SaveLayout writes a layout file | D4, D6 |
| A write checks first, and keeps links and permissions | D4, D6 |
| SaveLayout with a key sets the entry of a world | D4, D6 |
| UseLayout sets the layout of a device | D4, D6 |
| UseLayout refuses what it cannot apply | D4, D6 |
| An attached client gets a saved layout | D4, D6 |
| mu layout reaches only a private socket | D11 |
| EditLayout changes one line of a layout | D4, D6 |
| EditLayout refuses what it cannot save | D4, D6 |
| The world layouts table names a layout for a world | D4, D6 |
| UseLayout can set the layout of one world | D4, D6 |
| EditLayout of a built-in layout can name a world | D4, D6 |
| mu config reload applies the directory | D4, D6 |
| A save names the version that it started from | D4, D6 |
| An edit replaces another layout only on request | D4, D6 |
| A step of the configuration finds an old form by the content of a file | D6, D12 |
| A failed run puts back each file that it changed | D6, D12 |
| Each device has an id that never changes | D1 |
| The form of a device name | D1, D11 |
| The host of the server is one device | D2, D3 |
| The name of the host | D2 |
| Each name belongs to one device | D1, D2 |
| The settings of a device are found by its id | D6 |
| A settings file with a name that is no id is not used | D6 |
| mu config show can show another device | D6, D11 |
| mu client takes no device name | D11 |
| mu device list can print JSON | D4, D9 |
| mu device show prints one device | D7, D9 |
| mu device rename changes the name of a device | D8, D9 |
| A rename reaches a client that runs | D3, D5 |
| mu device edit opens the settings in an editor | D7, D9 |
| mu device edit saves the text of the editor | D7, D9 |
| mu device edit loses no text | D7, D9 |
| mu device revoke asks first and deletes the settings | D8, D9 |
| What a revoke refuses | D8, D9 |
| A verb acts on the device that it found | D4, D8, D9 |
| A device with the scope owner manages the devices | D4, D9 |
| A device file of the format 1 moves to the format 2 | D1 |
| A presence file of the format 2 keeps only the positions of the person | D10 |
| A client on the host works with no device file | D2, D6 |
| mu device list shows the devices | D4, D9 |
| The name of a paired device | D1, D11 |
| The name of the server in the link | D2 |
| The offer of a name | D2, D11 |
| The server keeps its keys and its devices in one private file | D1, D2 |
| A device file that the server cannot use | D2, D8, D9 |
| mu device revoke removes a device | D2, D8, D9 |
| A line of mu device list shows the presence | D9 |
| A revoke leaves no copy of the device file | D2, D8, D9 |
| The connection identifies the device of a report | D2, D3 |
| The positions of a presence file of the format 1 stay | D10 |
| A revoked device leaves no copy of the presence file | D8 |
| A device is attached while a client reports | D2, D10 |
| WatchPresence gives the records and the positions | D4, D10 |
| A revoke removes the record of the device | D8, D10 |
| A presence file that the server cannot use keeps its copies | D8, D10 |
| The presence file names a world by its id | D10 |
| The server copies a presence file before it moves it | D10 |
| The check of the configuration reports each bad file and each old form | D6, D12 |
| Each finished change saves the layout | D5, D6 |
| A failed save puts the layout of the server back | D5, D6 |
| The layout commands choose and name a layout | D5, D6 |
| The name of a layout saved from a built-in layout | D5, D6 |
| The layout-use-world and layout-forget commands set the layout of one world | D5, D6 |
| A change of an older layout is not saved | D5, D6 |
| A new layout with a taken name waits for a confirmation | D5, D6 |
| Before the warning, a choice counts and a save does not | D5, D6 |
| The verbs of the host refuse a joined server | D9 |
| The span of a report ends early | D3, D4 |
| The telemetry holds no presence | D3, D4 |
| No key and no link in the telemetry | D6 |
| The tab of a world marks unseen news | D2, D12 |
| A rename gives the layout entries the new key | D6, D12 |
| A rename writes the new name into the key bindings | D6, D12 |

## Reuse

- `DeviceId` in `crates/mu-server/src/devices/id.rs` (new) follows `WorldId` in `crates/mu-client/src/world_id.rs`. The strict check of the text moves from there and from `parse_id` in `crates/mu-drafts/src/lib.rs` to `crates/mu-proto/src/lib.rs`, and all three use it.
- `free_name` in `crates/mu-config/src/names.rs` is the loop of `part` in `crates/mu-core/src/import/beipmu.rs`. The importer and `first_name` both use it.
- The migration of the device file follows `to_ids` and `open_with` in `crates/mu-server/src/presence/store.rs`.
- The copies of both files come from `crates/mu-identity/src/private_file.rs`.
- The settings calls use `Store::write` and the conflict check of `put_layout` in `crates/mu-server/src/store.rs`, and `read_whole` and `write_whole` in `crates/mu-server/src/write.rs`.
- The verbs in `crates/mu-cli/src/device_verb.rs` use `server_of` of `crates/mu-cli/src/bootstrap.rs`, `call` of `crates/mu-cli/src/remote.rs` and `yes_from_stdin` of `crates/mu-cli/src/question.rs`.
- The form of `--json` follows `crates/mu-cli/src/world.rs`.
- The editor is `crates/mu-cli/src/editor.rs` (new). It uses the crate `tempfile`, which `crates/mu-cli/Cargo.toml` already has. It adds no crate.
- The event of the name follows `StoreHash` in `crates/mu-client/src/events.rs`.
- The access rules stay in `crates/mu-server/src/access/policy.cedar`.
- The old presence file for the test is `crates/mu-server/tests/data/presence-format-2.db` (new), beside `crates/mu-server/tests/data/presence-format-1.db`.

The change adds no trait and no seam. The new calls get their span from `call_span` in `crates/mu-server/src/service.rs`, so they need no span or metric of their own. No span and no log line of the presence holds the name of the host. The change builds no planned part of the target architecture. So no diagram gets or loses a part, and only the texts about the devices change in `architecture/model.c4`, `architecture/target.c4` and `architecture/views.c4`.

## Invariants

- I1: No two devices have one name, and at most one row is the host. Enforced: `crates/mu-server/src/devices/store.rs`. Test: `the_file_refuses_a_second_host_and_a_second_name`.
- I2: An id never changes and no other device gets it. Enforced: `crates/mu-server/src/devices/store.rs`. Test: `the_same_key_keeps_its_id`.
- I3: The device of a call comes from the connection, and no field of a request changes it. Enforced: `crates/mu-server/src/access.rs`. Test: `each_layout_call_acts_on_the_device_of_the_caller`.
- I4: No settings file of a revoked device stays, unless its delete failed and the answer names it. Enforced: `crates/mu-server/src/store/device.rs`. Test: `a_save_after_a_revoke_writes_nothing`, `a_layout_call_after_a_revoke_writes_nothing`.
- I5: A refused save of settings changes no byte. Enforced: `crates/mu-server/src/store/device.rs`. Test: `a_refused_save_of_settings_writes_nothing`.
- I6: A rename changes no file of the configuration and closes no connection. Enforced: `crates/mu-server/src/devices/registry.rs`. Test: `a_rename_keeps_the_connection_and_the_files`.
- I7: Each migration keeps the values that Migration Plan names. Enforced: `crates/mu-server/src/devices/store.rs`, `crates/mu-server/src/presence/store.rs`. Test: `a_device_file_of_format_1_gets_ids`, `a_presence_file_of_format_2_keeps_the_positions_of_the_person`.
- I8: A paired device with a lower scope than `owner` makes no call about the devices, and no paired device makes a pairing call. Enforced: `crates/mu-server/src/access/policy.cedar`. Test: `each_call_is_in_one_table` and the tests beside it in `crates/mu-server/src/access/tests.rs`.
- I9: `mu device edit` deletes no text of the person that the server did not store. Enforced: `crates/mu-cli/src/editor.rs` (new). Test: `device_edit_keeps_a_refused_text`.
- I10: A revoke and a save of settings change only the device whose id the verb found at its start. Enforced: `crates/mu-cli/src/device_verb.rs`, `crates/mu-server/src/devices/registry.rs`. Test: `a_rename_during_the_question_of_a_revoke`, `a_rename_during_an_edit`.

## Not covered

- A server with a journal in memory gives the host another id at each start. Its settings file from an earlier run then gets a notice. The option is for tests and trials, and it keeps nothing else either.
- A write of another program between the version check and the write of the settings. `write::write_whole` has the same limit for a layout.
- A kill of `mu device edit` while the editor runs. The file stays in the temporary directory, and nothing names it.
- A client of an older build on a new server. It sends a device name that the server ignores or takes for `mu config show --device`. The proposal says that the two builds do not work together for these calls.
- An editor that starts another process and ends at once, such as `code` with no `--wait`. The verb then sees no change and says `not changed`.
- The words of the pages. Review alone covers them.
