# Tasks

Load the skill `rust-best-practices` before a task changes Rust code.

## 1. The rename in the layout

- [ ] 1.1 Add `Change::Rename` to `crates/mu-config/src/layout/change.rs` as D1 says, with the anchors, the table, the written `show`, the leftover result and the refusals, and tests in a new file `crates/mu-config/tests/rename.rs` named for each scenario, with the property test of I1. Make sure that they pass. Verify with `cargo nextest run -p mu-config --locked`. Covers: The block-rename command renames a block; A rename keeps what a pane shows; A rename onto a leftover table says which table stays; A bad or taken name renames nothing

## 2. The API and the server

- [ ] 2.1 Add `Rename`, the field of `SaveLayoutRequest`, the change of `EditLayoutRequest` and the steps of D2 to `portal.proto`, and pass them through `mu-client`. Keep the steps in `mu-server`. Test each scenario in `crates/mu-cli/tests/config_store.rs`. Make sure that the API checks and the tests pass. Verify with `mise run check`. Covers: The server passes the renames of a save
- [ ] 2.2 Add `mu layout block-rename` to `crates/mu-cli/src/layout_verb.rs`, with tests in `crates/mu-cli/tests/layout.rs`. Make sure that they pass. Verify with `cargo nextest run -p mu-cli --test layout --locked`. Covers: mu layout block-rename renames a block

## 3. The client core

- [ ] 3.1 Swap the panes of a rename as D3 says, for a command, a step of an edit, a put-back and the steps of a configuration, and give the renames to the listener. Add the tests of I2 and I3 and of each scenario of the two requirements. Make sure that they pass. Verify with `cargo nextest run -p mu-model --locked`. Covers: A renamed block keeps its lines; Other clients follow a rename
- [ ] 3.2 Add the command `/block-rename` with its completion of block ids, the verb `rename` in the dictionary, and its tests in `crates/mu-model/tests/commands.rs`. Make sure that the dictionary test and these tests pass. Verify with `mise run check`. Covers: The block-rename command renames a block; A bad or taken name renames nothing
- [ ] 3.3 Keep the seen streams of D5 and give them in the snapshot, with a test of the limit and of the internal stream. Make sure that it passes. Verify with `cargo nextest run -p mu-model --locked`. Covers: The show line lists the streams that the client saw

## 4. Arrange mode

- [ ] 4.1 Change the entries and default keys of D6 and the message of an Enter with no binding, and move the scenarios of the changed requirements to Ctrl+S in `crates/mu-tui/tests/arrange.rs` and `crates/mu-cli/tests/client.rs`. Start a server of your own in a temporary directory and make sure that Ctrl+S reaches `mu client` in a real terminal. Verify with `mise run check`. Covers: The save key saves and Esc restores; A border can move in arrange mode; A change keeps the other lines of the plan; Arrange mode marks each block; Each finished change saves the layout; The default keys of arrange mode; The start of arrange mode ends a drag of a border; An arrange keymap with no key to leave the mode is refused
- [ ] 4.2 Add the text line of D4 for the name, keep a placed new block picked, show the layout name, and move the text of an editor and the input focus on a rename. Test each scenario by its name in `crates/mu-tui/tests/arrange.rs`, with I4, and update the snapshots. Make sure that they pass. Verify with `cargo nextest run -p mu-tui --test arrange --locked`. Covers: Arrange mode renames the picked block; The text line of arrange mode takes the text keys; A placed new block stays picked; The last row names the layout; A renamed block keeps its lines
- [ ] 4.3 Add the `show` line with its list and Tab, and the save-as line. Test each scenario by its name in `crates/mu-tui/tests/arrange.rs`, and the save-as with a server in `crates/mu-cli/tests/client.rs`. Make sure that they pass. Verify with `mise run check`. Covers: Arrange mode sets what a pane shows; The show line lists the streams that the client saw; Arrange mode saves the layout under a new name

## 5. Documentation

- [ ] 5.1 Update `guides/layouts.md` and the default keys of `guides/client.md`, and add a change note with `changie new` that names the two breaking keys. Make sure that the guide matches the client. Verify by a read of `docs/src/content/docs/guides/layouts.md`: a reader learns how to name a pane, how to say what it shows, which key saves and how to save under a new name. Covers: none
- [ ] 5.2 Update the dictionary of the commands in code, `guides/commands.md`, the glossary and the decision page Command names for `block-rename`, the three arrange entries and the verb `rename`, and review the three pages against the registry. Make sure that `/brand-compliance` finds no fault. Verify by a read of `docs/src/content/docs/guides/commands.md`: a reader finds each new entry with its key and argument. Covers: none
