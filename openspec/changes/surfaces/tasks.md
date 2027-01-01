# Tasks

A test name below stands in backticks. A scenario of a MODIFIED requirement that was there before keeps the test that it has today, and task 6.1 moves that test. The table "Scenario tests" at the end names the test of each new scenario. A test there on the built binary is in `crates/mu-cli/tests/surface.rs`, unless it has its file already. It lands with the first task after which it can pass, and task 8.1 runs all of them.

## 1. The two files

- [x] 1.1 Before the change of a format, make `crates/mu-server/tests/data/devices-format-2.db` and `crates/mu-server/tests/data/presence-format-3.db` with a build of `origin/main` and made-up names. The first one holds the host `desk` and the paired device `laptop` with the scope `play`. The second one holds a position 10 of the person for the stream `main`, and a last use of the host with a current world. Make sure that both have the format of their name. Verify with `sqlite3 crates/mu-server/tests/data/presence-format-3.db "PRAGMA user_version; SELECT kind, count(*) FROM records GROUP BY kind"`. Covers: none
- [x] 1.2 Add `SurfaceName` to `crates/mu-config/src/names.rs`, and `SurfaceId` in `crates/mu-server/src/devices/surface.rs`. Move the device file to the format 3 with the table `surfaces`, and add its reads and writes (D1). Make sure that each value of a file of the format 1 and of the format 2 stays, that SQLite refuses a second surface with one name on one device, and that a name of 0 and of 65 characters is refused and one of 64 is not. Verify with `cargo nextest run --locked -p mu-config -p mu-server --lib`. Covers: A device file of the format 2 gets the surfaces; A device file of the format 1 moves to the format 3; Each surface has an id that never changes; The form of a surface name
- [x] 1.3 Move the presence file to the format 4 with the table `surfaces`, and keep a record of each surface in the memory (D5). Drop the record of a surface that the device file does not have. Make sure that each record and each position of the format 3 stays, and that a report with no current world keeps the last world of its surface. Verify with `cargo nextest run --locked -p mu-server --lib --test presence`. Covers: A presence file of the format 3 keeps its records; A presence file of the format 2 keeps only the positions of the person; The presence file names a world by its id; The server copies a presence file before it moves it; A value with an id that the journal does not hold goes

## 2. The lock and the calls

- [x] 2.1 Add the open of a surface to the registry, with its lock in memory, the take-over by the same `client_id`, the wait for a free surface, the rename and the remove (D2). Test the wait with a paused clock: a surface that gets free within 500 ms opens, and one that stays in use is refused. Make sure that an open, a remove and a revoke each run in one hold of the lock. Verify with `cargo nextest run --locked -p mu-server --lib -E 'test(/devices::registry/)'`. Covers: A surface runs in one client at a time; A surface that runs is not removed; The surface default can be renamed and removed
- [x] 2.2 Add `mu.v1.SurfaceService` to `crates/mu-proto/proto/mu/v1/portal.proto` with its six calls, and serve `OpenSurface` as a stream that ends at the stop of the server (D2). A test connects over the Unix socket, drops the whole connection with no end of the stream, and waits until the surface is free. Make sure that this test passes before other work depends on the lock, and that an open with no `client_id` or with a bad one is `invalid_argument`. Verify with `cargo nextest run --locked -p mu-server --test devices -E 'test(/surface/)'`. Covers: The first start with a name makes the surface; A surface is free when the connection of its client ends
- [x] 2.3 Ask Cedar about the call for the service of the surfaces, and permit each of its calls by name (D8). Make sure that each call is in one table of the test, and that a call with no line in the policy is refused. Verify with `cargo nextest run --locked -p mu-server --lib -E 'test(/access/)'`. Covers: The calls that need the scope play; The calls about the devices and the surfaces need the scope owner
- [x] 2.4 Add `surface_id` to `ReportPresenceRequest` with its rule, and the surfaces to `PresenceRecord` (D5). Remove `host_of_run`. Let `last_used_ms` be optional, and list each surface of the device file, also one with no record. Extend the test `two_clients_of_a_device_after_a_restore` with the current world of each surface. Make sure that a report with no surface takes no value, that a start and an end of a surface wake `WatchPresence`, and that a server with a new presence file still lists a surface. Verify with `cargo nextest run --locked -p mu-server --lib --test presence --test devices`. Covers: The presence holds each surface; Each report names its surface; A device uses only its own surfaces; The host of the server is one device
- [x] 2.5 Serve `ListSurfaces` and `RenameSurface`, and the remove in its three steps in a task of its own (D9). Let a revoke delete the surfaces of the device in the file and in the presence (D1, D5). Make sure that a caller that goes away does not stop a remove, and that a rename to a name with a bad form changes nothing. Verify with `cargo nextest run --locked -p mu-server --lib --test devices`. Covers: A revoke of a device deletes its surfaces; mu surface rename changes the name of a surface

## 3. The settings

- [x] 3.1 Add the directory `clients/surfaces` to the store as the last layer, with the notices of D6. Teach the rename of a world the new place: it skips a file that no surface has, and it stops at a directory of `clients/surfaces` that it cannot read. Test an id that no surface has, and the id of a surface under the directory of another device. Make sure that a reload, a rename of a world, `mu migrate` and `mu doctor` find the file of a surface that exists. Verify with `cargo nextest run --locked -p mu-server --test store --test config_api --test config_migration`. Covers: The settings of a surface come after the settings of its device; The settings of a surface are a client layer; A settings file that no surface has is not used; The layer files of a client; Client layers merge from global to surface; The settings of a device are found by its id
- [x] 3.2 Give `SettingsOf` an optional surface, serve `GetSurfaceSettings` and `SaveSurfaceSettings`, and delete the settings of a surface in a remove and in a revoke (D6). Make sure that a refused save changes no byte, that a write after a remove writes nothing, that a file of the person that no surface has stays, and that a revoke and a remove whose delete fails still take effect and name the file. Verify with `cargo nextest run --locked -p mu-server --test store --test config_api`. Covers: A write makes the directories that it needs
- [x] 3.3 Add `surface_id` to `GetClientConfig` and to the three layout calls, with `base_name`, `kept_by` and the text for an entry of the device (D6, D7). Test a base name of 64 and of 65 characters for the field `layout`, `kept_by` for the same entry, for another entry and for the field, a `surface_id` with no `for_device`, and a request with a device and a surface. Make sure that a call with the surface of another device writes nothing. Verify with `cargo nextest run --locked -p mu-config -p mu-server --lib --test store --test config_api`. Covers: GetClientConfig resolves one client; SaveLayout writes a layout file; SaveLayout with a key sets the entry of a world; UseLayout sets the layout of a device or a surface; UseLayout refuses what it cannot apply; UseLayout can set the layout of one world; EditLayout refuses what it cannot save; EditLayout of a built-in layout can name a world; The base name of a surface

## 4. The client

- [x] 4.1 Add the open of a surface and its loop to `crates/mu-client/src/surface.rs`, and run the reports only within an open surface (D3). Test the loop with a fake server: the second open holds the id of the first answer and the same `client_id`. Let the end of the client close the reporter, with its last report and its wait of at most 500 ms (D4). Test both with a paused clock. Make sure that `in_use` and `permission_denied` end the loop, that each other error waits and opens again, and that a server that does not answer holds the end up for 500 ms and no longer. Verify with `cargo nextest run --locked -p mu-client`. Covers: A client keeps its surface after a restart of the server
- [x] 4.2 Give the core its surface: the notice of a new one, the last world at the end of the first list, the id in each call of the configuration and of a layout, the base name of a new layout, the loss of the surface, and the warning of a client with no surface (D3, D4, D7). Make sure that a rename of the surface changes the name of the next new layout with no restart, and that the help text of `layout-use` names the surface. Verify with `cargo nextest run --locked -p mu-model -p mu-tui`. Covers: A surface starts with its last current world; A layout command changes only the surface that runs it; Each finished change saves the layout; A failed save puts the layout of the server back; The layout commands choose and name a layout; The name of a layout saved from a built-in layout; The layout-use-world and layout-forget commands set the layout of one world; layout-forget leaves an entry of the device; A new layout with a taken name waits for a confirmation; The same save again replaces the layout; The output-set command changes the table of an output; The output-set command takes a list of worlds; The client draws the layout of the current world; A change of the layout needs the shown layout; The next layout starts at the key press; The detail area shows the selected entry
- [x] 4.3 Add `--surface` to `mu client`, open the surface before the screen, and end the client with its drafts saved after a loss of the surface (D3). Make sure that no call runs for a name with a bad form, and that each row of the table of D3 has a test. Verify with `cargo nextest run --locked -p mu-tui -p mu-cli --lib --test surface`. Covers: Each terminal client runs one surface of its device; A client that lost its surface to another client ends; A device with the scope read has no surfaces; A client on the host needs no device file for its screen; The client names itself to the server; The client starts a server; Each running client holds its own drafts

## 5. The verbs

- [x] 5.1 Move the shared parts of D9 to `crates/mu-cli/src/print.rs`, and let the verbs of today use them with no change of their output. Then add `mu surface list`, `show` and `rename` in `crates/mu-cli/src/surface_verb.rs`, with `--json` for the first two, and the search by name in `crates/mu-cli/src/surface_name.rs` (D9). Make sure that `list` prints no id with no flag, and that an unknown name changes nothing. Verify with `cargo nextest run --locked -p mu-cli`. Covers: A typed name finds a surface; mu surface list shows the surfaces; mu surface list can print JSON; mu surface show prints one surface
- [x] 5.2 Move the steps of `mu device edit` to `crates/mu-cli/src/editor.rs`, and add `mu surface edit` and `mu surface remove` (D9). Make sure that a refused text stays in a file with the mode 0600, that a rename while the editor is open saves to the same surface, and that a remove with no yes changes nothing. Verify with `cargo nextest run --locked -p mu-cli --test surface --test pairing`. Covers: mu surface edit opens and saves the settings; mu surface edit loses no text; mu surface remove asks first and deletes the settings; A verb of a surface acts on the surface that it found
- [x] 5.3 Add `--surface` to `mu layout use`, to `mu layout forget`, to each verb of `mu layout` that changes a layout, and to `mu config show` (D7, D9). Make sure that these flags work for a device with the scope `play`, and that `mu config show --surface` works with the scope `read`, and that each of them names a device file that the server cannot read. Verify with `cargo nextest run --locked -p mu-cli --test surface --test layout`. Covers: A layout verb can name a surface; A layout verb without a surface names the surfaces that keep their own choice; mu config show can show a surface; mu layout reaches only a private socket; A client on the host needs no device file for its screen

## 6. The tests of the other specs

- [x] 6.1 Give each test that starts a second client on the host a surface, and let the helper of `crates/mu-cli/tests/support/presence.rs` open one before it reports (D10). Move each test whose layout command wrote to the device to the file of the surface. Make sure that each test keeps its assertion. Verify with `cargo nextest run --locked -p mu-cli -p mu-server -p mu-model`. Covers: none
- [x] 6.2 Let the test `a_report_leaves_no_trace_in_the_export` report with the surface `amber-den`. Make sure that the export holds no name of a surface. Verify with `cargo nextest run --locked -p mu-cli --test telemetry`. Covers: The telemetry holds no presence

## 7. The pages and the note

- [x] 7.1 Update the guides Devices, Layouts and Client in `docs/src/content/docs/guides/`, and remove the sentence that a second screen must be another device. Make sure that the guide Client shows two terminals with two surfaces. Verify by a read of `docs/src/content/docs/guides/client.md`: a reader learns how to start a second surface, what comes back at the next start, and what the message about a surface in use means. Covers: none
- [x] 7.2 Update the command reference with `mu surface` and the flag `--surface`, the glossary, and the decision pages Surfaces, Ids and names, Presence, Configuration ownership and Command names. Make sure that each page says "surface" only for a running client and its settings. Verify by a read of `docs/src/content/docs/decisions/surfaces.md`: a reader learns what a surface holds, what stays with the device, and which parts are not built yet. Covers: none
- [x] 7.3 Update the page Stored data, the architecture pages, and the texts of `architecture/model.c4`, `architecture/target.c4` and `architecture/views.c4`. Make sure that the page Stored data names both new formats, the new directory and the old data files. Verify by a read of `docs/src/content/docs/contributing/stored-data.md`: a reader learns what each migration keeps. Covers: none
- [x] 7.4 Compare the pages with the verbs and flags that `mu surface --help`, `mu layout --help` and `mu config --help` list. The dictionary of the commands in code does not change, because the change adds no command inside the client. Make sure that no page says that a layout command writes to the device. Verify with `mise run docs:check`. Covers: none
- [x] 7.5 Add the change note with `changie new`, with the end of a second plain `mu client` first. Make sure that it names `mu client --surface` and the place where a layout command writes now. Verify with `PR_TITLE='feat(surfaces)!: surfaces of one device' mise run lint:change-note`. Covers: none

## 8. The whole change

- [x] 8.1 Merge the newest `origin/main`, and read `openspec/changes/` there for a change of the same requirements. Then run the whole check one time. Make sure that it passes. Verify with `mise run check`. Covers: none
- [x] 8.2 Run the built binary in a temporary directory with a server of `origin/main` first and this build second, and a layout in the settings of the host. Start `mu client`, `mu client --surface chat` and a second `mu client` in three terminals. Make sure that the two files move, that both surfaces show the layout of the device, that the third start fails with its message, and that a new start of `chat` shows its last world and layout. Verify with `env -i HOME=<temp> PATH="$PATH" mu surface list --json --server unix://<temp>/s.sock`. Covers: none

## Scenario tests

| Scenario | Test |
|---|---|
| Each terminal client runs one surface of its device: Three terminals | `three_terminals_run_three_surfaces` |
| The first start with a name makes the surface: The first start and the second start | `the_first_start_makes_a_surface` |
| The first start with a name makes the surface: The surface default | `the_surface_default_gives_no_notice` |
| The form of a surface name: A bad name | `a_client_with_a_bad_surface_name` |
| The form of a surface name: One name on two devices | `one_surface_name_on_two_devices` |
| Each surface has an id that never changes: An id after a rename and a restart | `a_surface_keeps_its_id` |
| Each surface has an id that never changes: A surface that is made again | `a_surface_that_is_made_again_has_a_new_id` |
| A surface runs in one client at a time: A second plain start | `a_second_plain_start_fails` |
| A surface runs in one client at a time: A second start with a name | `a_second_start_with_a_name_fails` |
| A surface is free when the connection of its client ends: A client that is killed | `a_killed_client_frees_its_surface` |
| A surface is free when the connection of its client ends: A server that is killed | `a_killed_server_frees_each_surface` |
| A client that lost its surface to another client ends: A second client takes the surface | `a_client_that_lost_its_surface_ends` |
| A client keeps its surface after a restart of the server: A restart with a journal file | `a_client_keeps_its_surface_over_a_restart` |
| A client keeps its surface after a restart of the server: A restart with a journal in memory | `a_client_makes_its_surface_again` |
| A surface starts with its last current world: The last world comes back | `the_last_world_comes_back` |
| A surface starts with its last current world: Another surface keeps its own world | `another_surface_starts_with_the_first_world` |
| A surface starts with its last current world: A world that is gone | `a_last_world_that_is_gone` |
| The settings of a surface come after the settings of its device: The surface wins over the device | `the_surface_wins_over_the_device` |
| The settings of a surface come after the settings of its device: The layout of the device before this build | `each_surface_shows_the_layout_of_the_device` |
| The settings of a surface are a client layer: Bad settings of a surface | `bad_settings_name_the_surface` |
| The settings of a surface are a client layer: A rename of a world | `a_world_rename_changes_the_settings_of_a_surface` |
| The settings of a surface are a client layer: The check of the installation | `doctor_checks_the_settings_of_a_surface` |
| A settings file that no surface has is not used: A file with the name of a surface | `a_settings_file_with_the_name_of_a_surface` |
| A layout command changes only the surface that runs it: A layout for one surface | `a_layout_command_writes_to_the_surface` |
| A layout command changes only the surface that runs it: The layout comes back | `the_layout_of_a_surface_comes_back` |
| A layout command changes only the surface that runs it: Two surfaces with one layout file | `two_surfaces_share_a_layout_file` |
| A layout verb can name a surface: The layout of a surface from the shell | `layout_use_for_a_surface` |
| A layout verb can name a surface: An unknown surface | `layout_use_for_an_unknown_surface` |
| A layout verb without a surface names the surfaces that keep their own choice: One surface with its own layout | `layout_use_names_the_surfaces_that_keep_theirs` |
| mu config show can show a surface: A surface of another device | `config_show_of_a_surface_of_another_device` |
| mu config show can show a surface: An unknown surface | `config_show_of_an_unknown_surface` |
| mu config show can show a surface: Both flags | `config_show_with_both_flags` |
| A typed name finds a surface: A surface of another device | `a_rename_of_a_surface_of_another_device` |
| A typed name finds a surface: An unknown name | `surface_show_of_an_unknown_name` |
| mu surface list shows the surfaces: One surface that runs and one that ended | `surface_list_shows_each_surface` |
| mu surface list shows the surfaces: No surface | `surface_list_with_no_surface` |
| mu surface list can print JSON: One surface | `surface_list_json` |
| mu surface show prints one surface: A surface with settings | `surface_show_prints_the_settings` |
| mu surface show prints one surface: A surface with no settings | `surface_show_with_no_settings` |
| mu surface rename changes the name of a surface: A rename of a surface that runs | `a_rename_of_a_surface_that_runs` |
| mu surface rename changes the name of a surface: A name in use | `a_surface_rename_to_a_name_in_use` |
| The surface default can be renamed and removed: A rename of default | `a_rename_of_default` |
| mu surface edit opens and saves the settings: A client that runs | `surface_edit_reaches_an_open_client` |
| mu surface edit opens and saves the settings: No change | `surface_edit_with_no_change` |
| mu surface edit loses no text: A bad value | `surface_edit_keeps_a_refused_text` |
| mu surface remove asks first and deletes the settings: A yes | `surface_remove_with_a_yes` |
| mu surface remove asks first and deletes the settings: A no | `surface_remove_with_a_no` |
| mu surface remove asks first and deletes the settings: The read positions stay | `a_remove_keeps_the_read_positions` |
| A surface that runs is not removed: A remove of a surface that runs | `a_remove_of_a_surface_that_runs` |
| A verb of a surface acts on the surface that it found: A rename during the question | `a_rename_during_the_question_of_a_remove` |
| A device with the scope read has no surfaces: Two clients that only read | `two_clients_with_the_scope_read` |
| A device with the scope read has no surfaces: A named surface with the scope read | `a_named_surface_with_the_scope_read` |
| A client on the host needs no device file for its screen: A damaged device file | `a_client_with_a_damaged_device_file` |
| A client on the host needs no device file for its screen: A layout for a surface with a damaged device file | `a_verb_for_a_surface_with_a_damaged_device_file` |
| A client on the host needs no device file for its screen: A layout command with no surface | `a_layout_command_with_no_surface` |
| A revoke of a device deletes its surfaces: A device with two surfaces | `a_revoke_deletes_the_surfaces` |
| The presence holds each surface: Two surfaces of one device | `the_presence_holds_two_surfaces` |
| The presence holds each surface: After the end and a restart | `the_presence_keeps_a_surface_over_a_restart` |
| Each report names its surface: A client of an older build | `a_report_with_no_surface` |
| A device uses only its own surfaces: A surface of another device | `a_layout_call_with_a_surface_of_another_device` |
| A device file of the format 2 gets the surfaces: A device from an older build | `a_device_file_of_format_2_gets_the_surfaces` |
| A presence file of the format 3 keeps its records: A presence file from an older build | `a_presence_file_of_format_3_keeps_its_records` |
| UseLayout sets the layout of a device or a surface: A surface with no settings | `use_layout_makes_the_settings_of_a_surface` |
| EditLayout refuses what it cannot save: An edit of a built-in layout for a surface | `an_edit_of_a_built_in_layout_for_a_surface` |
| The base name of a surface: A save from a built-in layout in another surface | `a_new_layout_has_the_name_of_the_surface` |
| layout-forget leaves an entry of the device: An entry of the device | `layout_forget_leaves_an_entry_of_the_device` |
| The telemetry holds no presence: A report in the export | `a_report_leaves_no_trace_in_the_export` |
| Each running client holds its own drafts: A second client | `a_second_client_has_its_own_drafts` |
| The detail area shows the selected entry: An entry with no key | `an_entry_with_no_key` |
| The client starts a server: Two clients start at the same time | `two_clients_start_at_the_same_time` |
