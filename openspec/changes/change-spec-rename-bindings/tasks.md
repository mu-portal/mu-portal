# Tasks

## 1. The key bindings of a rename

- [ ] 1.1 Add the test `only_a_binding_of_the_world_gets_the_new_name` to `crates/mu-cli/tests/world_rename.rs` (D3). It runs the scenarios "Each entry that takes a world" and "A binding that stays" through the `mu` binary. Make sure that it passes, and that it fails if the rename leaves out one of the four entries or changes a binding of `output-set`. Verify with `cargo nextest run -p mu-cli --test world_rename --locked -E 'test(=only_a_binding_of_the_world_gets_the_new_name)'`. Covers: A rename writes the new name into the key bindings
- [ ] 1.2 Run the test that exists for the scenario "A binding in each client layer file" and for the exception in the requirement of the layout entries: `the_bindings_and_the_entry_of_a_layer_get_the_new_name`. Make sure that it passes. Verify with `cargo nextest run -p mu-cli --test world_rename --locked -E 'test(=the_bindings_and_the_entry_of_a_layer_get_the_new_name)'`. Covers: A rename gives the layout entries the new key; A rename writes the new name into the key bindings
- [ ] 1.3 Run the tests that exist for the four scenarios of the layout entries, whose words stay: `a_world_entry_gets_the_new_key`, `an_entry_of_each_layer_moves`, `an_old_entry_of_the_new_name_is_replaced` and `a_layer_file_that_is_not_toml_is_refused`. Make sure that they pass. Verify with `cargo nextest run -p mu-cli --test world_rename --locked -E 'test(=a_world_entry_gets_the_new_key) or test(=an_entry_of_each_layer_moves) or test(=an_old_entry_of_the_new_name_is_replaced) or test(=a_layer_file_that_is_not_toml_is_refused)'`. Covers: A rename gives the layout entries the new key

## 2. The whole change

- [ ] 2.1 Run each check of the workspace. Make sure that all of them pass. Verify with `mise run check`. Covers: none
