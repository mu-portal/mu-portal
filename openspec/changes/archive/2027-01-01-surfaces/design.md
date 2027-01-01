# Design

## Context

See proposal.md for the reason. The facts of the code that shape the approach:

- `crates/mu-server/src/devices/registry.rs` holds the device file under one lock. A type there, `Registered`, frees the place of a connection when it is dropped.
- `ReportPresence` is a call where the client sends a stream and gets one answer at the end. So a client learns from it only at its end that the server refused it.
- `mu client` makes a list, reads the first store hash and reads its configuration before it opens the screen. An error up to that point goes to stderr with status 1.
- `crates/mu-server/src/store.rs` merges one file for each of the three places kind, OS and device. The walk of the configuration directory already finds a file at each depth.
- `crates/mu-server/src/access.rs` asks Cedar about a service. No service has calls with two scopes today.
- After the driver of the core ends with an error, the terminal client does not save the drafts one last time.

## Goals / Non-Goals

**Goals:**

- One place decides whether a client runs a surface, and that place holds no state on the disk.
- A client that lost its connection never loses its surface to its own old connection.
- The name of a surface is in one place, the device file. Each other place holds the id.

**Non-Goals:**

- A way to take a surface from the client that runs it.
- A command or a pane for the surfaces inside the client.

## Decisions

### D1: The device file holds the surfaces

The format 3 of the device file adds one table `surfaces`:

| Column | Type | Rule |
|---|---|---|
| `id` | TEXT | primary key, 26 characters |
| `device_id` | TEXT | not null, the id of a row of `devices` |
| `name` | TEXT | not null, unique together with `device_id` |

The move is one more `M::up` with SQL alone, because it makes no id. A revoke deletes the row of the device and the rows of its surfaces in one transaction.

`SurfaceId` in `crates/mu-server/src/devices/surface.rs` is a new type around `mu_core::Ulid`, in the form of `DeviceId`. So no code takes the id of a device for the id of a surface. `SurfaceName` in `crates/mu-config/src/names.rs` has the rule of a device name, and an error that says `surface`.

With a journal in memory, the tables are in memory too. The surfaces then live for one run of the server.

The alternative was a file for the surfaces alone. A revoke would then change two files, and one of them could fail.

### D2: An open stream is the lock of a surface

`OpenSurface` is a call where the server sends a stream. A client runs a surface as long as this stream is open. The registry keeps the surfaces that run in memory, under the same lock as the device file. So an open, a rename, a remove and a revoke never see half of another one.

The request holds:

| Field | Value |
|---|---|
| `name` | the name of the surface, such as `default` |
| `id` | empty at the start of a client. After that, the id of the surface that this client ran |
| `client_id` | a required ULID that the client makes at its start and keeps until its end. No file holds it. The rule is in the schema, so a request with no `client_id` or with a bad one is `invalid_argument` |

The server finds the surface in this order. If the device of the caller has a surface with `id`, it takes that one and does not look at `name`. Otherwise it takes the surface with `name`, and makes it if the device has none. The host becomes a device here, if it is none yet.

Each message of the answer holds one of three things:

| Message | When |
|---|---|
| `opened` | first message. It holds the id, the name, whether the surface is new, and the id of its last current world |
| `in_use` | first and only message. It holds the name of the surface, and the stream ends |
| `renamed` | the surface has a new name |

A surface that another client runs gives `in_use`. The same `client_id` does not count as another client: the new stream takes the place of the old one. The end of the old stream then frees nothing. This matters, because the server can notice a lost network about 15 seconds after the client, and the client must not lose its surface to its own old stream.

Before the server says `in_use`, it waits up to 500 ms for the surface to become free. A person can quit a client and start the next one at once, and the server can see the end of the old connection a moment later.

The stream ends at the stop of the server, as `WatchPresence` does. Its drop frees the surface, as the drop of `Registered` frees the place of a connection. A client that ends in any way closes its connection, and the end of a connection drops its streams.

The alternatives were:

- `ReportPresence` as the lock. The client would learn too late that the surface is in use.
- A call with one answer, and a lease that the client renews. It needs a time limit, and a killed client would block its surface until that limit.
- The error `aborted` in the place of the message `in_use`. The client would then read the meaning of a code, and it would take the name out of a text.

### D3: The client opens its surface before the screen, and keeps it open

`crates/mu-client/src/surface.rs` holds the calls of the client side. `mu client` opens the surface after the first list of the worlds and before it reads its configuration, all in the one wait of today.

| Answer | `mu client` | `mu client --surface <name>` |
|---|---|---|
| `opened` | runs the surface | runs the surface |
| `in_use` | exits with status 1 and the text of the spec | the same |
| `permission_denied` | runs with no surface | exits with status 1 and names the scopes `read` and `play` |
| `failed_precondition`, a device file that the server cannot read | runs with no surface | exits with status 1 and prints the text of the server, which names the file |
| another error | exits with status 1, as for a failed list | the same |

The name is checked in `run` of `crates/mu-cli/src/client.rs`, before any call. A check by `clap` would exit with status 2.

The setup of the core gets the id, the name, whether the surface is new and its last world. The driver gets the open stream. It runs `ReportPresence` only while that stream is open. When the stream ends, it opens the surface again with the id and the name, with the waits of `Reopen`. A client with no surface makes no report. It stays without a surface until its end.

The setup of such a client holds the text of the refusal in the place of the surface. Each command that chooses a layout then sends no call. It shows the warning `this client runs no surface, so it chooses no layout: <text of the refusal>`. That covers `/layout-use`, `/layout-use-world`, `/layout-forget`, `/layout-save`, the next layout, and a change of a built-in layout. A change of a layout of the player chooses nothing, so it still goes to the server.

After a new open, the driver gives the id and the name to the core. Another id makes the core read its configuration again. This happens after a restart of a server with its journal in memory.

If a new open gives `in_use`, the driver goes on, and the core gets the name of the lost surface. The terminal client then ends as after a quit with no question: it saves its drafts, closes the screen, prints the text of the spec and exits with status 1. An error of the driver would skip the last save of the drafts.

### D4: The last world of a surface comes with the open

The core keeps the world of the setup until its first list of the worlds ends. That world then gets the focus, if the list holds it. Otherwise the first world gets it, as today. While the first list runs, no world has the focus, so no other world shows first.

A client reports no current world until its first list ends. So a report with no current world does not change the last world of its surface. Only a removed world does that. The record of the device keeps its rule of today.

The reporter holds a change back for up to one second. So a client that ends in the normal way closes its reporter first: the reporter sends the newest state at once if it changed, ends the call, and waits up to 500 ms for the answer of the server. This happens after the last save of the drafts and before the connection closes. The driver gets the end through a signal, because today the drop of the driver ends the reports.

### D5: The presence keeps a record of each surface

The format 4 of the presence file adds one table `surfaces` with the columns `device_id`, `surface_id`, `last_used_ms` and `current_world_id`. The first two are the primary key. The migration is SQL alone and changes no other table.

A report holds `surface_id`, a required ULID. The rule is in the schema, so `checked` refuses a report with no surface with its text about different builds. The first message of a call decides the surface. The server attaches only a report whose surface belongs to the device of the caller. Otherwise the call ends with `not_found`.

The record of the device stays as it is. The record of a surface takes the values of its client. If an open finds no record of the surface or of its device, it makes one with the time of the open. So a surface is in the presence from its first start on, and a new connection of an idle client does not count as a use.

`PresenceRecord` gets a list `surfaces`, and `last_used_ms` becomes optional there and in each entry. The device file says which surfaces exist, and the presence only adds the last use and the world. So a surface with no record, for example after a loss of the presence file, is in the list with no last use, and a device with a surface always has a `PresenceRecord`. `ListSurfaces` reads the same function. Whether a client runs a surface comes from the registry, and not from the reports. So `mu surface list` and the lock never disagree. A start and an end of a surface wake `WatchPresence` through a signal of their own. `WatchConfig` does not wait for that signal.

At the start, the server drops each record of a surface that no row of the device file has, as it does for a device.

`host_of_run` in `crates/mu-server/src/devices.rs` goes. It gave an id to the reports of a host whose device file cannot be read, and such a client sends no reports now.

### D6: The settings of a surface are the last place of the store

The store gets the directory `clients/surfaces` with a path of two ids, and `ClientPart::resolve` takes the surface as its last layer. `layer_rule` knows the path, so the checks, the reload, `mu migrate` and `mu doctor` find the file with no code of their own.

The rename of a world has two rules of its own in `crates/mu-server/src/store/rename.rs`, and both must learn the new place. It skips a settings file that no device has, and now also one that no surface has. It refuses to run if it cannot read a directory of settings, and now also for `clients/surfaces` and for each directory in it. One function in `crates/mu-server/src/store/device.rs` says whether a path belongs to a device or a surface that exists, and the rename and the notices both use it. A good id of a surface under the directory of another device belongs to no surface.

`SettingsOf` in `crates/mu-server/src/store/device.rs` names a device, and optionally one surface of it. The read, the save, the delete and `with_choice` then work for both. Each write asks the registry in the write queue whether the device and the surface still exist, before it writes any file.

The function that gives the store the names of the devices also gives the names of the surfaces. The store uses them only for the text of a notice and to find a file that no surface has. If the server cannot read its device file, no such notice comes. `mu doctor` has no names, so it reports only a path of the wrong form.

A delete of a surface removes its file or link, and then the directory of the device if that is empty. A revoke deletes the settings of the device and of each surface in the same way. A file of the person that no surface has stays, and its directory with it.

`GetClientConfig` takes `surface_id`, and the server refuses a request that also names a device. The answer holds `surface_name`, which is empty for an id that no surface has. The client then has the settings of its device until D3 gives it another id. `mu config show --surface` prints nothing in that case and names the surface on stderr.

### D7: A layout call names the surface by its id

`SaveLayoutRequest`, `EditLayoutRequest` and `UseLayoutRequest` get `surface_id`. An empty one means the settings of the device, as today. A surface that the device of the caller does not have is `not_found`. In `SaveLayout`, a `surface_id` with no `for_device` is `invalid_argument`.

`base_name` in `crates/mu-config/src/world_name.rs` gives the name of the device for the surface `default`, and `<device>-<surface>` for another one. `save_target` takes this base in the place of the device name. The client and the server both call it, so they agree on the name. The base is a text and no `DeviceName`, because it can have more than 64 characters. `LayoutName` then refuses the name of the layout, with an error about a layout.

A removal of an entry that only the settings of the device hold is refused. The text of the server names `mu layout forget --world <world>`. The client shows it as the warning of a refused write, so it needs no rule of its own.

`UseLayoutResponse` and `EditLayoutResponse` get `kept_by`: the names of the surfaces of the device whose settings hold the same field or the same entry. It is empty for a call that names a surface. The verb prints one line for each name. The server finds these surfaces before the first write, so an error there writes nothing.

The help text of the command `layout-use` says `set the layout of this surface`.

### D8: The policy asks about a call where a service has two scopes

`OpenSurface` needs `play`, and the other calls of `mu.v1.SurfaceService` need `owner`. For this one service, the action of the question is `mu.v1.SurfaceService/<call>`. `crates/mu-server/src/access/policy.cedar` permits each of the six calls by its name. A new call with no line there is refused, because Cedar permits nothing by itself.

The alternatives were `OpenSurface` in `PlayService`, which takes the lock away from the other calls about surfaces, and one action for each call of the whole API. That second one makes 40 lines out of 8, for no other need.

### D9: The verbs of `mu surface` follow the verbs of `mu device`

`crates/mu-cli/src/surface_verb.rs` holds `list`, `show`, `rename`, `edit` and `remove`. What both groups of verbs need moves out of its place of today, and no copy stays:

| Part | From | To |
|---|---|---|
| pretty JSON with a line end | `device_verb.rs`, `world.rs` and `layout_verb.rs` | `print.rs` (new) |
| the columns of a list, with padded cells and no space at the end | `device_verb.rs` | `print.rs` (new) |
| `attached`, the last use, or `not attached` | `device_verb.rs` | `print.rs` (new), for a flag and an optional time |
| edit, compare, save against the version, keep a refused text | `device_verb.rs` | `editor.rs`, with the read and the save as arguments |
| a typed `<surface>` or `<device>#<surface>` to the ids of both | new | `surface_name.rs` (new) |

The last one takes a list of surfaces with their devices and the name of the device of the caller. Only the source of that list differs between the verbs. Each verb of `mu surface` reads `ListSurfaces` first and finds the id one time. Each later call sends the id of the device and the id of the surface. The answer of `ListSurfaces` says which device is the one of the caller, so `chat` with no device finds the right surface.

`edit` uses `crates/mu-cli/src/editor.rs`, with the shared steps of the table. `remove` uses `crates/mu-cli/src/question.rs`.

The server removes a surface in this order: the row and the check whether it runs, in one hold of the lock, then the record of the presence, then the settings in the write queue. If the last step fails, the answer says that the surface is gone and names the file that stays. The whole remove runs in a task of its own, as a revoke does.

`mu layout --surface` and `mu config show --surface` must work for a device with the scope `play` or `read`, and `ListSurfaces` needs `owner`. They take the list from the first message of `WatchPresence`, which has the scope `read` and holds each surface (D5). If the server cannot read its device file, that message holds no surface, so its field `records_error` gives the reason, and the verb ends with it. The name of the device of the caller comes from `GetClientConfig`.

### D10: The tests with two clients of one host name a surface

A test on the built binary that starts a second terminal client on the host gives it `--surface`. A test that reports with the API opens a surface first, through one helper in `crates/mu-cli/tests/support/presence.rs`. Each test keeps its name and its assertion.

## Migration Plan

The two files each move at the first start of the new build. No downgrade is supported.

1. `<journal>.devices` moves from the format 1 or 2 to the format 3. No value is lost, and no device has a surface.
2. `<journal>.presence` moves from the format 3 to the format 4. Each record and each position stays. A file of the format 1 or 2 also runs the steps of today.
3. `rusqlite_migration` runs both.
4. `private_file` keeps the copies `<journal>.devices.format-<n>` and `<journal>.presence.format-<n>` with no new code. The journal does not change, so it needs no copy.
5. Tests open the new files `devices-format-2.db` and `presence-format-3.db`, which a build of `origin/main` writes, and the files of the older formats.

The settings of the devices stay where they are. Each surface gets them as the layer before its own.

## Risks / Trade-offs

- [The end of a connection does not drop the stream, and a killed client blocks its surface] → Task 2.2 tests this with SIGKILL before other work depends on it.
- [A client that is alive but whose network is gone holds its surface] → The server sees the loss of a paired device after about 15 seconds. The proposal says it to the owner.
- [A typing mistake in `--surface` makes a surface] → The client shows the notice, and `mu surface remove` removes it. The owner chose this.
- [The sweep over the tests hides a lost check] → D10. A test goes only with its requirement.
- [Another lane changes `client-layout` or `layout-editing` first] → Before the push, read `openspec/changes/` on `origin/main` again.

## Requirement map

| Requirement | Decision |
|---|---|
| Each terminal client runs one surface of its device | D2, D3 |
| The first start with a name makes the surface | D1, D2, D3 |
| The form of a surface name | D1, D3 |
| Each surface has an id that never changes | D1 |
| A surface runs in one client at a time | D2, D3 |
| A surface is free when the connection of its client ends | D2 |
| A client that lost its surface to another client ends | D2, D3 |
| A client keeps its surface after a restart of the server | D2, D3 |
| A surface starts with its last current world | D4, D5 |
| The settings of a surface come after the settings of its device | D6 |
| The settings of a surface are a client layer | D6 |
| A settings file that no surface has is not used | D6 |
| A layout command changes only the surface that runs it | D7 |
| A layout verb can name a surface | D7, D9 |
| A layout verb without a surface names the surfaces that keep their own choice | D7 |
| mu config show can show a surface | D6, D9 |
| A typed name finds a surface | D9 |
| mu surface list shows the surfaces | D5, D9 |
| mu surface list can print JSON | D9 |
| mu surface show prints one surface | D6, D9 |
| mu surface rename changes the name of a surface | D2, D9 |
| The surface default can be renamed and removed | D2 |
| mu surface edit opens and saves the settings | D6, D9 |
| mu surface edit loses no text | D6, D9 |
| mu surface remove asks first and deletes the settings | D6, D9 |
| A surface that runs is not removed | D2, D9 |
| A verb of a surface acts on the surface that it found | D9 |
| A device with the scope read has no surfaces | D3, D8 |
| A client on the host needs no device file for its screen | D3, D5, D9 |
| The detail area shows the selected entry | D7 |
| A revoke of a device deletes its surfaces | D1, D5, D6 |
| The presence holds each surface | D5 |
| Each report names its surface | D5 |
| A device uses only its own surfaces | D5, D7 |
| A device file of the format 2 gets the surfaces | D1 |
| A presence file of the format 3 keeps its records | D5 |
| The calls that need the scope play | D8 |
| The calls about the devices and the surfaces need the scope owner | D8 |
| The client names itself to the server | D3, D6 |
| The client draws the layout of the current world | D6 |
| A change of the layout needs the shown layout | D7 |
| The next layout starts at the key press | D7 |
| The layer files of a client | D6, D7 |
| Client layers merge from global to surface | D6, D7 |
| GetClientConfig resolves one client | D6, D7 |
| SaveLayout writes a layout file | D6, D7 |
| SaveLayout with a key sets the entry of a world | D6, D7 |
| UseLayout sets the layout of a device or a surface | D6, D7 |
| UseLayout refuses what it cannot apply | D6, D7 |
| UseLayout can set the layout of one world | D6, D7 |
| EditLayout refuses what it cannot save | D6, D7 |
| EditLayout of a built-in layout can name a world | D6, D7 |
| A write makes the directories that it needs | D6, D7 |
| mu layout reaches only a private socket | D7, D9 |
| The host of the server is one device | D2, D5 |
| The settings of a device are found by its id | D6 |
| A device file of the format 1 moves to the format 3 | D1 |
| A presence file of the format 2 keeps only the positions of the person | D5 |
| The presence file names a world by its id | D5 |
| The server copies a presence file before it moves it | D5 |
| A value with an id that the journal does not hold goes | D5 |
| Each running client holds its own drafts | D3, D10 |
| Each finished change saves the layout | D7 |
| A failed save puts the layout of the server back | D7 |
| The layout commands choose and name a layout | D7 |
| The name of a layout saved from a built-in layout | D7 |
| The layout-use-world and layout-forget commands set the layout of one world | D7 |
| A new layout with a taken name waits for a confirmation | D7 |
| The same save again replaces the layout | D7 |
| The output-set command changes the table of an output | D7 |
| The output-set command takes a list of worlds | D7 |
| The base name of a surface | D7 |
| layout-forget leaves an entry of the device | D7 |
| The client starts a server | D3, D10 |
| The telemetry holds no presence | D5, D10 |

## Reuse

- `SurfaceId` in `crates/mu-server/src/devices/surface.rs` (new) follows `DeviceId` in `crates/mu-server/src/devices/id.rs`.
- `SurfaceName` follows `DeviceName` in `crates/mu-config/src/names.rs`, and both use one check of the characters.
- The table and its migration follow `crates/mu-server/src/devices/store.rs`, and the table of the presence follows `crates/mu-server/src/presence/store.rs`.
- The copies of both files come from `crates/mu-identity/src/private_file.rs`.
- The lock follows `Registered` in `crates/mu-server/src/devices/registry.rs`, and the stream follows `watch_stream` in `crates/mu-server/src/presence/api.rs`.
- The calls in `crates/mu-server/src/devices/surface_api.rs` (new) follow `crates/mu-server/src/devices/api.rs`.
- The client side in `crates/mu-client/src/surface.rs` (new) uses `Reopen` of `crates/mu-client/src/events.rs` and runs the reporter of `crates/mu-client/src/presence.rs`.
- The settings follow `crates/mu-server/src/store/device.rs`, with the writes of `crates/mu-server/src/write.rs`.
- The verbs in `crates/mu-cli/src/surface_verb.rs` (new) follow `crates/mu-cli/src/device_verb.rs`, and use `crates/mu-cli/src/editor.rs`, `crates/mu-cli/src/question.rs` and `crates/mu-cli/src/remote.rs`.
- The shared parts of the verbs go to `crates/mu-cli/src/print.rs` (new) and `crates/mu-cli/src/surface_name.rs` (new). `crates/mu-cli/src/world.rs`, `crates/mu-cli/src/layout_verb.rs` and `crates/mu-cli/src/device_verb.rs` then use them.
- The last save of the drafts is `save_last` in `crates/mu-tui/src/run.rs`.
- The old files for the tests are `crates/mu-server/tests/data/devices-format-2.db` (new) and `crates/mu-server/tests/data/presence-format-3.db` (new), beside `crates/mu-server/tests/data/presence-format-2.db`.

The change adds no crate, no trait and no seam. The new calls get their span from `call_span` in `crates/mu-server/src/service.rs`, and the opens of the client get theirs from `opened` in `crates/mu-client/src/telemetry.rs`. No span holds the name or the id of a surface. The gauge `mu.presence.attached` already counts the clients that run, so the change adds no metric.

The change builds a part of the target that the texts of the architecture model name, but no box of its own. So no diagram gets or loses a part, and only texts change in `architecture/model.c4`, `architecture/target.c4` and `architecture/views.c4`.

No fact about a third-party tool is new here. The migration library, Cedar, the streams of `connectrpc` and the editor are in use today in the same way. The one behavior that no test holds yet is the drop of a stream after a killed client, and task 2.2 tests it.

## Invariants

- I1: No two surfaces of one device have one name. Enforced: `crates/mu-server/src/devices/store.rs`. Test: `the_file_refuses_a_second_surface_with_one_name`.
- I2: At most one client runs a surface. Enforced: `crates/mu-server/src/devices/registry.rs`, `crates/mu-proto/proto/mu/v1/portal.proto`. Test: `a_surface_opens_one_time`, `an_open_with_a_bad_client_id`.
- I3: The end of an old stream never frees a surface that a newer stream holds. Enforced: `crates/mu-server/src/devices/registry.rs`. Test: `the_end_of_an_old_stream_frees_nothing`.
- I4: A surface that runs is not removed. Enforced: `crates/mu-server/src/devices/registry.rs`. Test: `a_remove_of_a_surface_that_runs`.
- I5: A call changes a surface of another device only with the scope `owner`. Enforced: `crates/mu-server/src/service.rs`, `crates/mu-server/src/access/policy.cedar`. Test: `a_layout_call_with_a_surface_of_another_device`, `a_report_with_a_surface_of_another_device`, `each_call_is_in_one_table`.
- I6: No settings file of a removed surface or of a revoked device stays, unless its delete failed and the answer names it. Enforced: `crates/mu-server/src/store/device.rs`. Test: `a_layout_call_after_a_remove_writes_nothing`, `a_revoke_deletes_the_surfaces`, `a_revoke_names_the_settings_that_stay`.
- I7: A layout command of a client changes no settings of its device. Enforced: `crates/mu-model/src/layouts.rs`. Test: `a_layout_command_writes_to_the_surface`, `a_layout_command_with_no_surface`.
- I8: Each migration keeps the values that Migration Plan names. Enforced: `crates/mu-server/src/devices/store.rs`, `crates/mu-server/src/presence/store.rs`. Test: `a_device_file_of_format_2_gets_the_surfaces`, `a_presence_file_of_format_3_keeps_its_records`.
- I9: A client that loses its surface saves its drafts before it ends. Enforced: `crates/mu-tui/src/run.rs`. Test: `a_client_that_lost_its_surface_ends`.
- I10: `mu surface edit` deletes no text of the person that the server did not store. Enforced: `crates/mu-cli/src/editor.rs`. Test: `surface_edit_keeps_a_refused_text`.
- I11: Each surface of the device file is in `WatchPresence` and in `ListSurfaces`. Enforced: `crates/mu-server/src/presence/api.rs`. Test: `a_surface_with_no_record_is_in_the_presence`.
- I12: A report with no current world never changes the last world of its surface. Enforced: `crates/mu-server/src/presence.rs`. Test: `a_report_with_no_world_keeps_the_last_world`.
- I13: A world switch before a normal quit reaches the server, if the server answers within 500 ms. Enforced: `crates/mu-client/src/presence.rs`. Test: `the_last_report_goes_out_at_the_end`.
- I14: The server uses and changes no settings file that no surface has. `mu migrate --apply` is the one exception: if the file needs a migration, it rewrites this file too, and keeps a copy of it. Enforced: `crates/mu-server/src/store/device.rs`, `crates/mu-server/src/store/rename.rs`. Test: `settings_with_an_id_that_no_surface_has`, `a_world_rename_skips_the_settings_of_no_surface`.

## Not covered

- A client that is killed loses a world switch of its last second. The reporter holds a change back for that time, and a killed client sends nothing more. The same holds for a quit while the server does not answer.
- A client on the host with a damaged device file reports nothing. So the marks of the lines that the person sees there do not change, and `mu client` shows no last world. A repair of the file and a new start of the client bring both back.
- A client that started with no surface gets none later, also if the device file is repaired while it runs. Its layout commands show the warning of D3 until a new start.
- A client of another program that calls `ReportPresence` for a surface that it did not open. The server takes the report if the surface belongs to the device. All clients of one device have the same rights.
- A `client_id` that two clients send on purpose. Both then run one surface. Each client makes its own ULID, so this needs a changed client on the same device.
- A server with a journal in memory gives its surfaces other ids at each start. The settings files of an earlier run then get a notice, as the file of the host does.
- An empty directory in `clients/surfaces/`. The snapshot of the configuration holds only files, so no notice comes.
- A report that arrives after the remove of its surface, from a client whose stream just ended. The record stays in the presence file until the next start, which drops it. No list shows it.
- The words of the pages. Review alone covers them.
