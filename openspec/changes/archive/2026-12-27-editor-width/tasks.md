# Tasks

Load the skill `rust-best-practices` before a task changes Rust code. Each test has the name of its scenario in snake case, unless a task gives another name. A scenario that exists keeps its test. Before a test acts, it waits for the state that it needs in the component that takes the action.

## 1. The line, the tree and the writer

- [x] 1.1 Let `Step` hold a size and a `max`, and let the reader and `Display` take and write both, as D1 says. Give the generators `size`, `step` and `a_move` in `crates/mu-config/tests/layout.rs` both values. Test the scenarios "Both sizes read back", "The max before the width", "Two sizes on an output" and "A width out of range" there. Make sure that `a_step_reads_back` passes with both sizes. Verify with `cargo nextest run -p mu-config --test layout --locked`. Covers: An editor beside another block takes a width; The size of a block
- [x] 1.2 Add the function of `SizeRule`, `Place::dir` and `Step::takes_size`, and let `dir_of` and `made` ask them, as D2 says. Test the scenarios "A width on a second editor", "A count of columns on an editor", "An editor along the left edge", "A count of rows on an editor" and "A percent on an editor at the bottom edge" in `crates/mu-config/tests/layout.rs`. Change `a_bad_editor_size` for the sizes that are good now. Make sure that the tests pass. Verify with `cargo nextest run -p mu-config --test layout --locked`. Covers: An editor beside another block takes a width; The editor grows with its text
- [x] 1.3 Let the writer carry both sizes, as D6 says. Test the scenario "A plan that mu writes again keeps the width" in `crates/mu-tui/tests/app.rs`. Make sure that `any_layout_reads_back` and the test of the scenario fail before the change of `stands` and `step`, and pass after it. Verify with `cargo nextest run -p mu-config -p mu-tui --test layout --test app --locked`. Covers: An editor beside another block takes a width; The width of an editor has the controls of each other pane

## 2. The solver

- [x] 2.1 Keep 10 columns for a part with a size, as D4 says. Test the scenarios "The width of an editor in a narrow terminal", "The width of an editor inside a narrow column" and "An editor with no width in a narrow terminal" in `crates/mu-config/tests/layout.rs`. Let `a_text_pane_keeps_its_smallest_size` check the smallest width of each editor too. Make sure that the second one fails if only `sizes_with` knows the smallest width, and the third one if each editor keeps 10 columns. Verify with `cargo nextest run -p mu-config --test layout --locked`. Covers: A small terminal keeps each pane usable
- [x] 2.2 Test the six scenarios of the rows in `crates/mu-tui/tests/app.rs`, with no change of the solver, as D8 says: "A column beside the editor keeps its rows", "Two columns above the editor", "A part with a size above the editor", "A large part with a size above the editor", "Editors one above the other" and "An editor takes the rows left over". Test "A width and a max together" and "An editor counts its rows at its width" there too. Make sure that the tests pass. Verify with `cargo nextest run -p mu-tui --test app --locked`. Covers: An editor takes rows only from its own split; The editor grows with its text; Editors side by side take the same rows; An editor beside another block takes a width

## 3. The controls

- [x] 3.1 Let `border_owner` ask `takes_size`, as D3 says. Test the scenarios "A drag of the rule between two editors", "A drag past the smallest editor" and "The rule above an editor does not move" in `crates/mu-tui/tests/app.rs`. Test "A smaller editor in arrange mode", "A larger editor with no width yet" and "An editor below its anchor in arrange mode" in `crates/mu-tui/tests/arrange.rs`. Make sure that the tests pass. Verify with `cargo nextest run -p mu-tui --test app --test arrange --locked`. Covers: The width of an editor has the controls of each other pane
- [x] 3.2 Let `resize` set one size and keep the other one, as D5 says. Test the scenarios "A width by a command keeps the max", "A max by a command keeps the width", "A fill clears both sizes" and "A width on an editor below its anchor" in `crates/mu-tui/tests/app.rs`, and "A width from the shell" in `crates/mu-cli/tests/layout.rs`. Make sure that the tests pass. Verify with `cargo nextest run -p mu-tui -p mu-cli --test app --test layout --locked`. Covers: The width of an editor has the controls of each other pane; The block commands hide and resize a block
- [x] 3.3 Let `fill` refuse the first line, and let the reason name only blocks that can take a size, as D7 says. Test the scenarios "A fill of the first block", "A first block with no block beside it that takes a size", "A first block beside a block with no size", "A first block between a block with a size and one with none" and "A fill of a first editor with a max" in `crates/mu-tui/tests/app.rs`, and "A fill of the first block from the shell" in `crates/mu-cli/tests/layout.rs`. Make sure that the first one fails before the change. Verify with `cargo nextest run -p mu-tui -p mu-cli --test app --test layout --locked`. Covers: The block of the first line takes no size

## 4. The tables and the pages

- [x] 4.1 Test the scenario "Each field of a table" in `crates/mu-config/tests/layout.rs`. The code does not change. Make sure that the test passes. Verify with `cargo nextest run -p mu-config --test layout --locked`. Covers: The tables of a layout are checked
- [x] 4.2 Change the guide of the layouts: the sizes, the section "Several editors" and the row of `/block-size`. Change the sentence on sizes in the decision page of the layout model. Make sure that the build of the docs passes. Verify with `mise run docs:check`. Verify by a read of `docs/src/content/docs/guides/layouts.md`: a reader learns which editor takes a width, how to write a width with a `max`, what `fill` removes, and which order of the lines keeps the rows of a side column while the editor grows. Verify by a read of `docs/src/content/docs/decisions/layout-model.md`: a reader learns that an editor takes a width beside another block, and that its text decides its rows. Covers: none

## 5. The whole change

- [x] 5.1 Add a change note of the kind Added for the width, and one of the kind Fixed for the notice, with `changie new`. Make sure that the check of the notes passes. Verify with `mise run lint:changes`. Covers: none
- [x] 5.2 Run every check of the workspace. Make sure that the checks pass. Verify with `mise run check`. Covers: none

## Workflow follow-up

- Run the implementation review and the suite review, and open the pull request with `Closes` for #908, #836, #910 and #911.
- After the merge, archive the change in its own pull request, and run the project skill `tracking-audit`.
