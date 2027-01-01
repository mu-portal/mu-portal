# Tasks

A test name below stands in backticks. Each scenario of a MODIFIED requirement that only got another path or lost a flag keeps the test that it has today, and task 5.4 moves that test. The table "Scenario tests" at the end names the test of each other scenario.

## 1. The device file and the registry

- [x] 1.1 Move the strict check of the text of a ULID to `written_ulid` in `crates/mu-proto/src/lib.rs`, and use it in `WorldId::parse` and in `parse_id` of `mu-drafts` (D1). Move the loop for a free name from the importer to `free_name` in `crates/mu-config/src/names.rs` (D2). Make sure that the tests of world ids, drafts and the importer pass with no change. Verify with `cargo nextest run --locked -p mu-proto -p mu-config -p mu-client -p mu-drafts -p mu-core`. Covers: none
- [x] 1.2 Add `DeviceId` in `crates/mu-server/src/devices/id.rs`, and move the device file to the format 2 with one table for the host and the paired devices (D1). Write the migration with a hook that gives each device an id. Make sure that the old file opens with each value of the format 1, and that SQLite refuses a second host and a second name. Verify with `cargo nextest run --locked -p mu-server --lib -E 'test(/devices::store/)'`. Covers: Each device has an id that never changes; A device file of the format 1 moves to the format 2; The form of a device name
- [x] 1.3 Give the registry the host, its first name, the rename, the live name of a connection and one signal for each change (D2, D3, D5). Keep the tables in memory for a server with no journal file. Test `first_name` with one table, `the_first_name_of_each_host_name`: `my desk!` and an empty host name give `host`, a taken `host` gives `host-2`, a taken `desk` and `desk-2` give `desk-3`, and a taken name of 64 characters gives a name of 64 characters that ends with `-2`. Make sure that a rename closes no connection, and that the host alone starts no iroh. Verify with `cargo nextest run --locked -p mu-server --lib --test devices`. Covers: The host of the server is one device; The name of the host; Each name belongs to one device; A rename reaches a client that runs; The name of a paired device; The server keeps its keys and its devices in one private file
- [x] 1.4 Before the change of the presence format, make `crates/mu-server/tests/data/presence-format-2.db` with a build of `origin/main` and made-up names. Make sure that it holds a position of the person, a record of a client on the host and a record of a paired device. Verify with `sqlite3 crates/mu-server/tests/data/presence-format-2.db "PRAGMA user_version; SELECT kind, count(*) FROM positions GROUP BY kind"`. Covers: none
- [x] 1.5 Key the presence by `DeviceId`, and move its file to the format 3 (D10). Remove `Key` and the forget. The test `a_copy_that_the_server_cannot_delete` then revokes `laptop` in the place of its forget. Make sure that the positions of the person stay from the formats 1 and 2, and that no row holds a name or a hash. Verify with `cargo nextest run --locked -p mu-server --lib --test presence`. Covers: A presence file of the format 2 keeps only the positions of the person; The connection identifies the device of a report; The positions of a presence file of the format 1 stay; A revoked device leaves no copy of the presence file; A device is attached while a client reports; WatchPresence gives the records and the positions; A revoke removes the record of the device; The presence file names a world by its id; The server copies a presence file before it moves it

## 2. The calls and their rules

- [x] 2.1 Change `crates/mu-proto/proto/mu/v1/portal.proto` as the table of D4 says, with `reserved` for each field that goes. Put the pairing calls into `PairingService`, and give `DeviceService` the rule of the scope `owner` in `crates/mu-server/src/access/policy.cedar`. Make sure that each call is in one table of the test. Verify with `cargo nextest run --locked -p mu-server --lib -E 'test(/access/)'`. Covers: The calls about the devices need the scope owner; The calls that only the host can make; A device with the scope owner manages the devices
- [x] 2.2 Serve `ListDevices` with the id and `has_settings`, `RenameDevice`, and the revoke that refuses the host and the caller and deletes the settings in a task of its own (D8). Make sure that a caller that goes away does not stop the delete. Verify with `cargo nextest run --locked -p mu-server --lib --test devices`. Covers: mu device rename changes the name of a device; What a revoke refuses; mu device revoke removes a device; A revoke leaves no copy of the device file; A device file that the server cannot use; A presence file that the server cannot use keeps its copies
- [x] 2.3 Send `device_name` in `GetClientConfig` and `WatchConfig`, take it as an event in `mu-client`, and put it into the state of `mu-model` (D5). Remove the device from the reports and from the calls of the model. Make sure that the next saved layout has the new name with no restart. Verify with `cargo nextest run --locked -p mu-client -p mu-model`. Covers: The core reports its presence; The client names itself to the server; The span of a report ends early; The telemetry holds no presence; No key and no link in the telemetry; The name of a layout saved from a built-in layout

## 3. The settings by id

- [x] 3.1 Resolve the layer of a device by its `DeviceId`, and give each notice of D6 (D6). Make sure that `mu doctor` reports a name that is no id. Verify with `cargo nextest run --locked -p mu-server --test store --test config_api`. Covers: The settings of a device are found by its id; A settings file with a name that is no id is not used; A client on the host works with no device file; The layer files of a client; GetClientConfig resolves one client; The server checks every client layer at start
- [x] 3.2 Make the layout calls act on the device of the caller (D2, D4, D7). The test `a_refused_layout_call_makes_no_device` runs `mu layout use gone` and an edit of a layout of the player on a server where no client ran. The test `a_layout_call_after_a_revoke_writes_nothing` calls `UseLayout` with the id of a revoked device. Make sure that both leave no file and no device, and make sure that a field of a request changes no other device. Verify with `cargo nextest run --locked -p mu-server --test store --test config_api`. Covers: SaveLayout writes a layout file; SaveLayout with a key sets the entry of a world; UseLayout sets the layout of a device; UseLayout refuses what it cannot apply; EditLayout changes one line of a layout; EditLayout refuses what it cannot save; UseLayout can set the layout of one world; EditLayout of a built-in layout can name a world; A write checks first, and keeps links and permissions
- [x] 3.3 Add the read and the save of the settings, and the delete for the revoke, with `FileVersion` in the place of `LayoutVersion` (D7). Make sure that a refused save changes no byte, and that a save after a revoke writes nothing. Verify with `cargo nextest run --locked -p mu-server --test store --test config_api`. Covers: none

## 4. The verbs

- [x] 4.1 Remove `--device` from `BootstrapArgs` and `MU_DEVICE` from the code, and give `mu config show` a flag of its own (D11). Make `mu pair --device` set the name of the host (D2). Test a name of a paired device there before and after the host is a device. Make sure that `mu join` still offers a name, and that `mu pair` still offers one for a host name that is no device name. Verify with `cargo nextest run --locked -p mu-cli --test bootstrap --test pairing`. Covers: mu client takes no device name; mu config show can show another device; mu config show prints one client configuration; mu layout reaches only a private socket; The name of the server in the link; The offer of a name
- [x] 4.2 Let `mu device` work on a joined server, add `--json`, `show` and `rename`, add the question to `revoke`, and remove `forget` and `DevicePattern` (D9). Make sure that `revoke` with no yes changes nothing. Verify with `cargo nextest run --locked -p mu-cli --test presence --test pairing --test remote`. Covers: mu device list can print JSON; mu device show prints one device; mu device list shows the devices; A line of mu device list shows the presence; A joined server needs no socket; The verbs of the host refuse a joined server; mu device revoke asks first and deletes the settings; A verb acts on the device that it found
- [x] 4.3 Add `mu device edit` with `crates/mu-cli/src/editor.rs` (D9). A test uses a small script as the editor. Make sure that a refused text stays in a file with the mode 0600. Verify with `cargo nextest run --locked -p mu-cli --test config_store -E 'test(/device_edit/)'`. Covers: mu device edit opens the settings in an editor; mu device edit saves the text of the editor; mu device edit loses no text

## 5. The tests of the other specs

- [x] 5.1 Add the helper `host_device` to `crates/mu-cli/tests/support/mod.rs`, and remove `TEST_DEVICE` (D12). Make sure that no test depends on the host name of the machine. Verify with `cargo nextest run --locked -p mu-cli --test layout`. Covers: none
- [x] 5.2 Change the test `a_second_screen_loses_the_mark` in `crates/mu-cli/tests/presence.rs` to the host and a paired device. Make sure that the mark goes on the other device. Verify with `cargo nextest run --locked -p mu-cli --test presence -E 'test(=a_second_screen_loses_the_mark)'`. Covers: The tab of a world marks unseen news
- [x] 5.3 Search the code, the scripts, the tests, the runner of the recordings and the spikes for `MU_DEVICE`, `ForgetDevices` and `device forget`. Make sure that only the change note and the reserved names hold them. Verify with `rg -n 'MU_DEVICE|ForgetDevices|device forget' crates scripts mise.toml docs/pictures spikes`. Covers: none
- [x] 5.4 Move each other test that uses a device name to `host_device` or to the id. Make sure that each test keeps its assertion. Verify with `cargo nextest run --locked -p mu-cli -p mu-server`. Covers: The fields of a client layer; The table keys.modal binds the keys of a modal; The table keys.completion binds the keys of the completion menu; The table keys.arrange binds the keys of arrange mode; A wheel name binds a step of the mouse wheel; A key of the keys table can be a key sequence; A bad key sequence makes its layer bad; A key is not both a binding and the start of a sequence; The step command-names rewrites old entry names; The table seen sets when a line counts as seen; The field game-blink sets the blink of game text; The table time-dividers turns each kind of time divider off; A binding gives its entry an argument; The step key-arguments rewrites the old values; The table keys.confirm binds the keys of the confirm box; At most one output is the main output; The client draws the layout of the current world; A notice has a level; A warning or an error shows in the alert bar; A list of segments replaces the earlier list; The theme table sets each field of a style; Client layers merge from global to device; A bad layer is skipped as a whole; The revision of a client configuration; The server keeps and writes the result of a reload; An attached client gets a new configuration; A client gets the notices of its bad layers at attach; The layout files; The layout field names the layout in use; An attached client gets a saved layout; The world layouts table names a layout for a world; mu config reload applies the directory; A save names the version that it started from; An edit replaces another layout only on request; A step of the configuration finds an old form by the content of a file; A failed run puts back each file that it changed; The check of the configuration reports each bad file and each old form; Each finished change saves the layout; A failed save puts the layout of the server back; The layout commands choose and name a layout; The layout-use-world and layout-forget commands set the layout of one world; A change of an older layout is not saved; A new layout with a taken name waits for a confirmation; Before the warning, a choice counts and a save does not; A rename gives the layout entries the new key; A rename writes the new name into the key bindings

## 6. The pages and the note

- [x] 6.1 Update the guides Devices, Layouts and Client in `docs/src/content/docs/guides/`. Make sure that the guide Devices gives the move of an old settings file in its order: `mu client` one time, `mu config reload`, and then the move to the path of the notice. Verify by a read of `docs/src/content/docs/guides/devices.md`: a reader learns how to list, rename, edit and revoke a device, how to move an old settings file, and that a client on a forwarded socket counts as the host. Covers: none
- [x] 6.2 Update the glossary, the decision pages Surfaces, IDs and names, Presence, Device pairing, API access, Configuration ownership and Command names, the architecture page Server and clients with the texts of `architecture/model.c4`, `architecture/target.c4` and `architecture/views.c4`, and the page Stored data. Make sure that the page Stored data names both new formats and their old data files. Verify by a read of `docs/src/content/docs/contributing/stored-data.md`: a reader learns what each migration keeps and drops. Covers: none
- [x] 6.3 Compare the pages with the verbs that `mu device --help` lists. The dictionary of the commands in code does not change, because the change adds no client command. Make sure that no page names a verb, a flag or a variable that went. Verify with `! rg -n 'MU_DEVICE|device forget|client --device|layout [a-z]+ .*--device' docs/src README.md`. Covers: none
- [x] 6.4 Add the change note with `changie new`, with the move of an old settings file first. Make sure that it names each flag, variable and verb that went. Verify with `PR_TITLE='feat(devices)!: id and rename' mise run lint:change-note`. Covers: none

## 7. The whole change

- [x] 7.1 Merge the newest `origin/main`, and read `openspec/changes/` there for a change of the same requirements. Then run the whole check one time. Make sure that it passes. Verify with `mise run check`. Covers: none
- [x] 7.2 Run the built binary in a temporary directory with a server of `origin/main` first and this build second. Start `mu client` one time and run `mu config reload` before the move of the settings file. Make sure that the two files move, that the notice of the reload names the new path, and that `mu device rename` reaches an open client. Verify with `env -i HOME=<temp> PATH="$PATH" mu device list --json --server unix://<temp>/s.sock`. Covers: none

## Scenario tests

| Scenario | Test |
|---|---|
| The calls about the devices need the scope owner: A paired device with the scope owner | `an_owner_device_makes_each_call_about_the_devices` |
| The calls about the devices need the scope owner: A device with a lower scope | `a_lower_scope_makes_no_call_about_the_devices` |
| Each device has an id that never changes: A rename keeps the id | `a_rename_keeps_the_id_over_a_restart` |
| Each device has an id that never changes: The same key pairs again | `the_same_key_keeps_its_id` |
| Each device has an id that never changes: A pairing after a revoke | `a_pairing_after_a_revoke_gives_a_new_id` |
| The form of a device name: A name of 64 characters | `a_device_name_of_64_characters` |
| The form of a device name: A name of 65 characters | `a_device_name_of_65_characters` |
| The host of the server is one device: Two clients on the host | `two_clients_on_the_host_are_one_device` |
| The host of the server is one device: A layout before the first client | `a_layout_makes_the_host_a_device` |
| The host of the server is one device: No client ran on the host | `another_verb_makes_no_device` |
| The host of the server is one device: The old verb | `device_has_no_verb_forget` |
| The name of the host: The first name | `the_first_name_of_the_host` |
| The name of the host: A paired device has the host name | `the_host_gets_the_next_free_name` |
| Each name belongs to one device: A pairing with the name of the host | `a_pairing_with_the_name_of_the_host` |
| Each name belongs to one device: A name of a paired device for the host | `pair_with_the_name_of_a_paired_device` |
| The settings of a device are found by its id: The settings of the host | `the_settings_of_the_host` |
| The settings of a device are found by its id: A paired device | `the_settings_of_a_paired_device` |
| The settings of a device are found by its id: Bad settings | `bad_settings_name_the_device`, `bad_settings_name_the_device_after_a_rename`, `a_missing_layout_in_the_settings_names_the_device` |
| A settings file with a name that is no id is not used: A file from an older build | `a_settings_file_with_a_name` |
| A settings file with a name that is no id is not used: The person moves the file | `a_moved_settings_file_applies` |
| A settings file with a name that is no id is not used: An id that no device has | `a_settings_file_with_an_unknown_id` |
| mu config show can show another device: Another device | `config_show_of_another_device` |
| mu config show can show another device: An unknown name | `config_show_of_an_unknown_name` |
| mu client takes no device name: The old flag | `client_has_no_device_flag` |
| mu client takes no device name: The old variable | `the_old_device_variable_does_nothing` |
| mu device list can print JSON: The host and a paired device | `device_list_json` |
| mu device list can print JSON: No id with no flag | `device_list_prints_no_id` |
| mu device show prints one device: A device with settings | `device_show_prints_the_settings` |
| mu device show prints one device: An unknown name | `device_show_of_an_unknown_name` |
| mu device rename changes the name of a device: A rename of the host | `a_rename_of_the_host` |
| mu device rename changes the name of a device: A name in use | `a_rename_to_a_name_in_use` |
| mu device rename changes the name of a device: A bad name | `a_rename_to_a_bad_name` |
| A rename reaches a client that runs: A layout after a rename | `a_rename_reaches_an_open_client`, `a_rename_alone_sends_the_new_name` |
| mu device edit opens the settings in an editor: The first settings of a device | `device_edit_makes_the_first_settings` |
| mu device edit opens the settings in an editor: From another machine | `device_edit_from_a_paired_device` |
| mu device edit saves the text of the editor: A client that runs | `device_edit_reaches_an_open_client` |
| mu device edit saves the text of the editor: No change | `device_edit_with_no_change` |
| mu device edit loses no text: A bad value | `device_edit_keeps_a_refused_text`, `device_edit_keeps_the_text_of_a_new_file_private` |
| mu device edit loses no text: A change in the meantime | `device_edit_refuses_a_change_in_the_meantime` |
| A verb acts on the device that it found: A rename during the question | `a_rename_during_the_question_of_a_revoke` |
| A verb acts on the device that it found: A rename during the edit | `a_rename_during_an_edit` |
| mu device revoke asks first and deletes the settings: A yes | `device_revoke_with_a_yes` |
| mu device revoke asks first and deletes the settings: A no | `device_revoke_with_a_no` |
| What a revoke refuses: The host | `device_revoke_refuses_the_host` |
| What a revoke refuses: The device itself | `device_revoke_refuses_the_device_itself` |
| A device with the scope owner manages the devices: A revoke from another device | `an_owner_device_revokes_another` |
| A device with the scope owner manages the devices: A device with the scope play | `a_play_device_renames_nothing` |
| A device with the scope owner manages the devices: A pairing from another device | `an_owner_device_opens_no_pairing` |
| A device file of the format 1 moves to the format 2: A device from an older build | `a_device_file_of_format_1_gets_ids`, `a_device_of_an_older_build_needs_no_new_pairing` |
| A presence file of the format 2 keeps only the positions of the person: A presence file from an older build | `a_presence_file_of_format_2_keeps_the_positions_of_the_person` |
| A client on the host works with no device file: A damaged device file | `the_host_works_with_a_damaged_device_file` |
| mu device list shows the devices: A connected device | `device_list_shows_a_connected_device` |
| mu device list shows the devices: No device | `device_list_with_no_device` |
| The connection identifies the device of a report: The host and a paired device | `the_host_and_a_paired_device_have_two_records` |
| The connection identifies the device of a report: A pairing with a new name | `a_new_name_of_the_same_key` |
| The positions of a presence file of the format 1 stay: A name that the journal holds | `format_1_keeps_a_position_with_a_known_name` |
| The positions of a presence file of the format 1 stay: A name that the journal does not hold | `format_1_drops_a_position_with_an_unknown_name` |
| A revoked device leaves no copy of the presence file: Two copies and a part file | `a_revoke_deletes_the_copies` |
| A revoked device leaves no copy of the presence file: One copy | `a_revoke_deletes_one_copy_of_the_presence` |
| A revoked device leaves no copy of the presence file: A file that is no copy | `a_file_that_is_no_copy_stays` |
| A revoked device leaves no copy of the presence file: A copy that the server cannot delete | `a_copy_that_the_server_cannot_delete` |
| A revoked device leaves no copy of the presence file: A second try | `the_next_write_deletes_the_copy` |
| A revoked device leaves no copy of the presence file: A write that fails after a copy that stays | `a_failed_write_after_a_copy_that_stays` |
| A revoked device leaves no copy of the presence file: A copy that stays after a write that failed | `a_copy_that_stays_after_a_failed_write` |
| A revoked device leaves no copy of the presence file: A write that removes no record | `a_write_with_no_removed_record_keeps_the_copies` |
| A revoked device leaves no copy of the presence file: A revoke of a device with no record | `a_revoke_with_no_record_deletes_the_copies` |
| The calls that only the host can make: The Unix socket | `the_host_opens_a_pairing` |
| The span of a report ends early: A bad first report | `a_bad_first_report_marks_its_span` |
| The tab of a world marks unseen news: A second screen | `a_second_screen_loses_the_mark` |
| mu device edit loses no text: An editor that fails | `device_edit_with_a_failed_editor` |
| mu device revoke asks first and deletes the settings: Settings that the server cannot delete | `device_revoke_with_settings_that_stay`, `device_revoke_with_settings_that_the_server_cannot_look_for` |
| The server keeps its keys and its devices in one private file: The file of the first client | `the_first_client_makes_the_device_file` |
