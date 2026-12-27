# Tasks

Load the skill `rust-best-practices` before a task changes Rust code. Each test has the name of its scenario in snake case, unless a task gives another name. Before a test acts, it waits for the state that it needs in the component that takes the action.

## 1. The check

- [x] 1.1 Add the test `the_first_list_between_a_command_and_its_enter` to `crates/mu-tui/tests/update.rs`, as D2 says. Make sure that it fails before the change of `has_its_layout`, with `/tab-next` still in the editor. Then change `has_its_layout` as D1 says, with the comments of `Needs`. Make sure that the test passes. Verify with `cargo nextest run -p mu-tui --test update --locked`. Covers: A step of a tab needs the shown tab
- [x] 1.2 Test the scenarios "A click on a tab after a change of the current world", "The pane of another world", "A reply after a change of the current world" and "A reply for the pane of another world" in `crates/mu-model/tests/seen.rs`. The scenarios that exist keep their tests `the_layout_changed_before_a_tab_step`, `two_tab_steps_from_one_snapshot` and `another_tab_in_front_before_a_reply`. Then let `has_its_layout` skip `has_its_tabs` for a moment, and make sure that the two tests of another world fail. Make sure that all tests pass after that. Verify with `cargo nextest run -p mu-model --locked`. Covers: A step of a tab needs the shown tab; The entry tab-send needs the shown tab

- [x] 1.3 Let `reply_check` in `crates/mu-model/src/tab_commands.rs` use `find_shown`, as D4 says. Test the scenario "The world of the tab left the list" in `crates/mu-model/tests/seen.rs`, with the older and the newest snapshot, and make sure that it fails before the fix. The scenarios that exist keep their tests. Add the case to the list in the guide of the layouts. Make sure that the test passes. Verify with `cargo nextest run -p mu-model --locked`. Verify by a read of `docs/src/content/docs/guides/layouts.md`: a reader learns that `tab-send` sends nothing if the world of the tab is no longer in the list. Covers: The entry tab-send refuses with a reason

## 2. The built client

- [x] 2.1 Let `a_reply_goes_to_the_world_of_the_tab` in `crates/mu-cli/tests/client.rs` wait for the current world, as D3 says. Make sure that the test passes and that no wait time changes. Verify with `cargo nextest run -p mu-cli --test client --locked`. Covers: The entry tab-send needs the shown tab

## 3. The whole change

- [x] 3.1 Add a change note of the kind Fixed with `changie new`. Make sure that the check of the notes passes. Verify with `mise run lint:changes`. Covers: none
- [x] 3.2 Open the follow-up issue for `pane-next` and a click on a block of a stack, with the label `kind:followup`. Run every check of the workspace. Make sure that the checks pass. Verify with `mise run check`. Covers: none
