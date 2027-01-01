# Tasks

A test name below stands in backticks. The table "Scenario tests" at the end names the test of each scenario. A test there runs the built binary. A test of the settings verbs is in `crates/mu-cli/tests/settings_fields.rs` and lands with task 3.1 or 3.2. The table names the file of each other test.

## 1. The field

- [ ] 1.1 Add `Field` in `crates/mu-config/src/field.rs`, with the paths of D1, the values of D2 and the text for `get`. Test each form of a path, an unknown path, a table with no key, two spellings of one key, the key `.` in each context, a key sequence, each kind of value, a theme color as a number, and a `leader` of digits. Add the property test `a_value_reads_back_from_its_text` over a theme, a label and a list, with the strategy of `crates/mu-config/tests/theme.rs`. Make sure that `each_plain_field_reads_its_own_text` goes over the whole list `FIELD_PATHS`. Verify with `cargo nextest run --locked -p mu-config --lib -E 'test(/field::/)'`. Covers: The settings verbs take a name and the path of a field; A value is a text with no quotes; The settings verbs find a key by its meaning

## 2. The server

- [ ] 2.1 Let `edit_field` in `crates/mu-server/src/write.rs` take a `Field` and a TOML value, and keep the comments and the headers (D4). Turn `with_choice` into `with_field` (D3), and move `has_field` and the three layout calls to the new form. First write `an_edit_keeps_each_comment`, and see it fail for the comment at the end of a line and for the comment above a removed entry. Test a table with a header, an inline table on several lines with a comment line, dotted keys and a file with no last line end. Compare the whole text when `unset` removes the first plain field under a comment, with a plain field after it, with only a table after it and with nothing after it. For a file with CRLF line ends, compare the fields and the comments. Change `a_device_write_keeps_each_other_line` in `crates/mu-server/tests/store.rs`, so that the header of an empty table stays, and give its lines comments. Make sure that the tests of `mu layout use` and `mu layout forget` pass, and that a changed assertion there is only about an empty table header. Verify with `cargo nextest run --locked -p mu-server -p mu-cli -E 'test(/write::/) | binary(layout) | binary(store)'`. Covers: set writes one field and keeps the rest; unset removes one field and keeps the rest; The settings verbs find a key by its meaning
- [ ] 2.2 Add `set_field` to `crates/mu-server/src/store/device.rs` as D3 says. Test `a_refused_field_writes_nothing` for a bad value, an unknown layout, an unknown layout of a world and a bad layer, `a_field_of_a_revoked_device_writes_nothing`, `a_field_of_a_removed_surface_writes_nothing`, two changes that wait in the queue at the same time, and the same value with other quotes. Make sure that a change of nothing leaves the time of the last change of the file as it is, and that `unset` with no settings makes no file and no directory. Verify with `cargo nextest run --locked -p mu-server --lib -E 'test(/store::/)'`. Covers: The settings verbs write only good settings; A change of nothing is no error; Two changes at the same time both stay; set names each surface that keeps its own value
- [ ] 2.3 Add `SetDeviceField` and `SetSurfaceField` to `crates/mu-proto/proto/mu/v1/portal.proto`, serve them, and add their methods to `PortalClient`. Add the line of the policy and of the schema (D6), and both calls to the table in `crates/mu-server/src/access/tests.rs`. Make sure that an unknown id is `not_found`, that a path or a value that is bad is `invalid_argument`, and that the error holds the path. Verify with `cargo nextest run --locked -p mu-server -E 'test(/access::/) | binary(devices)'`. Covers: The settings verbs need the scope owner; The calls about the devices and the surfaces need the scope owner; The settings verbs write only good settings
- [ ] 2.4 Put the default keys into `ClientLayer::defaults()` (D7). First write `the_default_keys_of_the_answer_change_no_keymap` in `crates/mu-tui/tests/keymap.rs`: a property over the bindings of two layers, which compares the keymap from the bindings of the layers alone with the keymap from the merge with the defaults, for each key context. Correct each test that lists all bindings of an answer. Make sure that the two keymaps are equal, also in the order of the keys. Verify with `cargo nextest run --locked -p mu-config -p mu-tui -p mu-server`. Covers: The server sends each key in effect
- [ ] 2.5 Move the rule about a table with no way out to `crates/mu-config/src/layer.rs`, apply it in the server and remove it from the client (D8). Move the tests of the rule in `crates/mu-tui/tests/question.rs` and `crates/mu-tui/tests/arrange.rs` to the crate that now holds it. Make sure that the other tables of the layer still apply, and that the client shows the warning one time. Verify with `cargo nextest run --locked -p mu-config -p mu-tui -p mu-server -p mu-cli -E 'binary(keys) | binary(question) | binary(arrange) | binary(store) | binary(config_store) | binary(client)'`. Covers: An arrange keymap with no key to leave the mode is refused; A confirm keymap with no answer is refused

## 3. The verbs

- [ ] 3.1 Add `set` and `unset` to `mu device` and `mu surface` in `crates/mu-cli/src/field_verb.rs` (D5). Share the output lines as D5 says. Make sure that a value that starts with `-` reaches the server, and that each control character of a name from the server is written as U+FFFD. Verify with `cargo nextest run --locked -p mu-cli --test settings_fields`. Covers: The settings verbs take a name and the path of a field; set writes one field and keeps the rest; A value is a text with no quotes; set names each surface that keeps its own value; unset removes one field and keeps the rest; A change of nothing is no error; Two changes at the same time both stay
- [ ] 3.2 Add `get` with `--json`, `--os` and `--kind` to both nouns, and let `render` read each field with the same function (D5). Make sure that `get` prints for each field of `FIELD_PATHS` the same value as `mu config show`, and that a notice goes to stderr. Verify with `cargo nextest run --locked -p mu-cli --test settings_fields --test cli`. Covers: get prints the value in effect; get says that a field has no value; get prints the source with --json; get takes the OS and the kind of the client; The settings verbs need the scope owner; The settings verbs find a key by its meaning

## 4. The pages

- [ ] 4.1 Load the skill `simple-english`. Add the verbs to the decision page `docs/src/content/docs/decisions/command-names.md` and to the guides `docs/src/content/docs/guides/devices.md` and `docs/src/content/docs/guides/client.md`. In `docs/src/content/docs/guides/layouts.md`, replace the step that deletes the line `layout` in the editor with `mu surface unset <name> layout`. Name the verbs in the entry of a client layer in `docs/src/content/docs/glossary.md`, and in `docs/src/content/docs/decisions/configuration-ownership.md` if that page lists the writers of the settings. In the client guide, correct the two passages about a table with no way out and the part about `mu config show`. Add the two calls to `docs/src/content/docs/decisions/api-access.md` and `docs/src/content/docs/architecture/server-and-clients.mdx`. The dictionary of the client commands and the command reference stay, because no client command changes. Make sure that each example on a page ran on the built binary with this output. Verify with `mise run docs:check`. Covers: none
- [ ] 4.2 Review the changed pages against the help text of the six verbs and against the nouns and the verbs of `crates/mu-tui/src/dictionary.rs`. Make sure that one word has one meaning on each page and in the help text. Verify with `cargo run --locked -q -p mu-cli -- device --help`. Covers: none
- [ ] 4.3 Add a change note of the kind Added with `changie new`. Add a second note of the kind Changed for the default keys in `mu config show`. Make sure that the first one names the verbs of both nouns. Verify with `mise run lint:change-note`. Covers: none

## 5. The whole change

- [ ] 5.1 Run each check of the workspace. Make sure that it ends with exit status 0. Verify with `mise run check`. Covers: none

## Scenario tests

| Scenario | Test |
|---|---|
| A field of each table | `set_writes_a_field_of_each_table` |
| A surface of another device | `set_writes_the_settings_of_a_surface_of_another_device` |
| An unknown field | `an_unknown_field_is_refused` |
| A table is no field | `a_table_is_no_field` |
| An unknown name | `an_unknown_device_is_named` |
| A value of another layer | `get_prints_a_value_of_another_layer` |
| The value of the device and the value of the surface | `get_prints_the_value_of_the_device_and_of_the_surface` |
| A default and a list | `get_prints_a_default_and_a_list` |
| A default key | `get_prints_a_default_key` |
| A layout that does not exist | `get_prints_the_layout_in_use` |
| Bad settings | `get_names_a_layer_that_is_not_used` |
| A key with no binding | `get_of_a_key_with_no_binding_fails` |
| A world entry with a layout that does not exist | `get_of_an_unused_world_entry_fails` |
| The source of a value | `get_prints_the_source_as_json` |
| Another OS | `get_takes_the_os` |
| Comments | `set_keeps_the_comments` |
| A client that runs | `set_changes_a_client_that_runs` |
| Each kind of value | `set_takes_each_kind_of_value` |
| The other spelling | `set_finds_a_key_with_another_spelling` |
| A bad value | `set_refuses_a_bad_value` |
| An unknown layout | `set_refuses_an_unknown_layout` |
| Settings that are already bad | `set_and_unset_leave_bad_settings` |
| A surface with its own value | `set_names_a_surface_with_its_own_value` |
| The shared value applies again | `unset_gives_the_shared_value_back` |
| The last field of a table | `unset_keeps_the_header_of_a_table` |
| The same change two times | `a_change_of_nothing_is_no_error` |
| No settings | `unset_with_no_settings_makes_none` |
| Two fields from two programs | `two_programs_set_two_fields` |
| A device with the scope play | `a_device_with_the_scope_play_is_refused` |
| A device with the scope owner | `a_device_with_the_scope_owner_sets_a_field` |
| The default keys show | `the_default_keys_show` in `crates/mu-cli/tests/config_store.rs` |
| A layer binds a default key | `a_layer_binds_a_default_key` in `crates/mu-cli/tests/config_store.rs` |
| A default key that clashes | `a_default_key_that_clashes_is_left_out` in `crates/mu-cli/tests/config_store.rs` |
| The layer stays good, for arrange keys | `the_layer_stays_good` in `crates/mu-cli/tests/config_store.rs` |
| The layer stays good, for confirm keys | `a_layer_with_no_key_that_cancels_stays_good` in `crates/mu-cli/tests/config_store.rs` |

Each other scenario of a changed requirement keeps the test that it has.
