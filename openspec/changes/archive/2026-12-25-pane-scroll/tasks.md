# Tasks

Load the skill `rust-best-practices` before a task changes Rust code. Each test has the name of its scenario in snake case, unless a task gives another name. Before a test acts, it waits for the state that it needs in the component that takes the action.

## 1. The wheel

- [x] 1.1 Add `run_entry_in` to `crates/mu-tui/src/update.rs` and `default_place` to `crates/mu-tui/src/geometry.rs` as D1, D2 and D3 say, and give `wheel` the cell. Test each scenario of the requirement and the property test of I1 in `crates/mu-tui/tests/app.rs` and `crates/mu-tui/tests/update.rs`, and keep the tests of the wheel in a modal, in arrange mode and under the minimum as they are. Make sure that they pass. Verify with `cargo nextest run -p mu-tui --locked`. Covers: The wheel scrolls the pane under the pointer; Keys and the mouse scroll the pane
- [x] 1.2 Add the test `the_wheel_scrolls_the_pane_under_the_pointer` to `crates/mu-cli/tests/client.rs`, which turns the wheel over a second output in the built client. Make sure that it passes, and that it fails without 1.1. Verify with `cargo nextest run -p mu-cli --test client --locked`. Covers: The wheel scrolls the pane under the pointer

## 2. The scroll keys

- [x] 2.1 Add the entry `scroll-next`, its two default keys and the parts `title-scroll` and `scroll-unseen` to `mu-config`, as D9 says. Test the built-in values in `crates/mu-config/tests/theme.rs`, and the two scenarios of `mu config show` in `crates/mu-cli/tests/config_store.rs`. Update each test and snapshot that lists the entries, the keys or the parts. Run `pnpm keys:build` in `docs/`. Make sure that the tests and `pnpm keys:check` pass. Verify with `cargo nextest run -p mu-config -p mu-cli --locked`. Covers: The scroll parts have a style; The built-in styles of the scroll parts
- [x] 2.2 Add `scroll_block`, `scroll_place` and `Action::ScrollNext` as D3 and D4 say, and move the id with a rename as D5 says. Test each scenario of the six requirements and the property test of I2 in `crates/mu-tui/tests/app.rs` and `crates/mu-tui/tests/update.rs`. Make sure that they pass. Verify with `cargo nextest run -p mu-tui --locked`. Covers: One output pane has the scroll keys; The default pane of the scroll keys; The entry scroll-next gives the scroll keys to the next output pane; The scroll keys stay with their block; The choice of a pane for the scroll keys ends; Keys scroll the pane to its ends
- [x] 2.3 Draw the name of the chosen pane as D6 says. Test the text, the color and the attributes of the cells, add an `insta` snapshot of a screen with three outputs, and test the sequence `leader s n`. Make sure that they pass. Verify with `cargo nextest run -p mu-tui --locked`. Covers: The title row shows the pane with the scroll keys; The default sequences of the panes
- [x] 2.4 Change `submit` and the two submit actions as D8 says. Test each scenario of the requirement and the scenario "Enter keeps the place of another pane" in `crates/mu-tui/tests/app.rs`. Make sure that they pass. Verify with `cargo nextest run -p mu-tui --locked`. Covers: A typed scroll command keeps the scroll position; Keys and the mouse scroll the pane

## 3. The mark for newer lines

- [x] 3.1 Add `left_at` and `set_anchor` to `crates/mu-tui/src/pane.rs`, and draw the mark as D7 says. Test each scenario, the style of the cell, the property test of I3 and the test of I4 in `crates/mu-tui/tests/pane.rs`, and add an `insta` snapshot. Make sure that they pass. Verify with `cargo nextest run -p mu-tui --test pane --locked`. Covers: A scrolled pane marks the newer lines below

## 4. Documentation

- [x] 4.1 Update the guide of the client: the wheel, the scroll keys, the mark and the two tables of the theme parts. Make sure that the guide matches the client. Verify by a read of `docs/src/content/docs/guides/client.md`: a reader learns which pane the wheel and the scroll keys move, and what the two marks mean. Covers: none
- [x] 4.2 Update the first page of the client. Make sure that it matches the client. Verify by a read of `docs/src/content/docs/start/client.md`: a new player learns that the wheel scrolls the pane under the pointer, and that Alt+S gives the scroll keys to the next pane. Covers: none
- [x] 4.3 Update the guide of the layouts and the decision page Layout model. Make sure that both pages agree with the spec. Verify by a read of `docs/src/content/docs/guides/layouts.md`: a reader learns when the pane of a world has the scroll keys and when another pane has them. Verify by a read of `docs/src/content/docs/decisions/layout-model.md`: a reader learns the same rule and its reason. Covers: none
- [x] 4.4 Update the command reference, the glossary and the decision page Command names for `scroll-next` and the term "scroll keys", and review the three pages against the registry. The dictionary in code needs no new word. Make sure that the skill `brand-compliance` finds no fault. Verify by a read of `docs/src/content/docs/guides/commands.md`: a reader finds `scroll-next` with its keys and its meaning. Verify by a read of `docs/src/content/docs/glossary.md`: a reader learns that the scroll keys can move another pane than the one of the current world, and that this is not the focus. Covers: none
- [x] 4.5 Add the change notes with `changie new`: one of the kind Added for `scroll-next` and the mark, one of the kind Changed for the wheel, and one of the kind Fixed for the typed scroll commands. Make sure that the check of the notes passes. Verify with `mise run lint:changes`. Covers: none

## 5. The whole change

- [x] 5.1 Run every check of the workspace and of the docs. Then start a server and a client of your own in a temporary directory, with an explicit `--server` address and a clean environment, and look at the two marks in a real terminal. Make sure that the checks pass and that both marks are easy to see. Verify with `mise run check && mise run docs:check`. Covers: none
