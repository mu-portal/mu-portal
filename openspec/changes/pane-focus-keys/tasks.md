# Tasks

## 1. The default keys

- [ ] 1.1 In `Keymap::default` of `crates/mu-tui/src/keymap.rs`, bind Alt+Right and Alt+Down to `focus-next`, Alt+Left and Alt+Up to `focus-prev`, Ctrl+N to `history-next` and Ctrl+P to `history-prev`, as D1 and D2 say, and update its doc comment. Add the test `the_focus_keys_are_off_ctrl_n_and_ctrl_p` to `crates/mu-tui/tests/keymap.rs`: the defaults bind the four Alt keys to the focus entries, and Ctrl+N and Ctrl+P to the history entries. Change the rows of the first table of the part "Default keys" of `docs/src/content/docs/guides/client.md` to the new keys, so that `the_guide_lists_every_default_key` passes. Make sure that the tests pass. Verify with `cargo nextest run -p mu-tui --test keymap --locked`. Covers: Keys move the focus; Ctrl+P and Ctrl+N act as Up and Down

## 2. The tests of the terminal client

- [ ] 2.1 In `crates/mu-tui/tests/app.rs`, change each press of Ctrl+N or Ctrl+P that moves the focus to Alt+Right or Alt+Left, as D3 says, and rename `ctrl_n_moves_focus`, `ctrl_p_wraps_around` and `ctrl_n_wraps_at_the_end` after their new keys. Add the tests `the_second_pair_moves_the_focus` and `ctrl_n_and_ctrl_p_keep_the_focus` for the scenarios "The second pair" and "Ctrl+N and Ctrl+P keep the focus", and the tests `ctrl_p_and_ctrl_n_walk_the_history` and `ctrl_p_inside_a_pose_moves_the_cursor` for the requirement "Ctrl+P and Ctrl+N act as Up and Down". Change each other test of `crates/mu-tui/tests/` that presses Ctrl+N or Ctrl+P to move the focus, and each test of the help that expects `ctrl+n` in the row of `focus-next`. Make sure that the tests pass. Verify with `cargo nextest run -p mu-tui --locked`. Covers: Keys move the focus; Each world keeps its own scroll position; Alt+Enter sends each line as a command; The sends to a world go in order; A refusal changes only its world; The client takes back the texts that wait when the stream ends; Each world keeps an input history; Each world keeps its own editor; Ctrl+P and Ctrl+N act as Up and Down; The keys of an entry come from the keymaps in use; The keys of an entry show its key sequences; The default sequences of the panes; The blocks of the screen; A layout can hold several editors
- [ ] 2.2 In `crates/mu-cli/tests/client.rs`, change each send of `\x0e` or `\x10` that moves the focus by a default key to `\x1b[1;3C` or `\x1b[1;3D`, as D3 says. Change `the_default_keys_stay`, `a_removed_binding` and `a_binding_replaces_a_default` to the scenarios of the delta of client-config, and add `a_layer_brings_back_the_old_focus_keys` for the scenario "A layer brings back the old focus keys". Change each other test of `crates/mu-cli/tests/` that presses a default focus key, and each that expects `ctrl+n` in the help. Make sure that the tests pass. Verify with `cargo nextest run -p mu-cli --locked`. Covers: The keys table binds a key to an entry; The keys of an entry come from the keymaps in use; The blocks of the screen; A layout can hold several editors

## 3. The guides and the change note

- [ ] 3.1 In `docs/src/content/docs/guides/client.md`, change the example of the layers and the note on terminals, as D4 says. In `docs/src/content/docs/guides/first-run.md`, change the rows of Ctrl+N and Ctrl+P in the table of keys to the new focus keys, and add Ctrl+P and Ctrl+N to the row of Up and Down. Make sure that the documentation builds, and that the pages name no issue, no pull request and no commit. Verify with `mise run docs:check`. Verify by a read of `docs/src/content/docs/guides/client.md`: the reader learns which keys move the focus, what Ctrl+P and Ctrl+N do in the editor, how to bring back the old keys, and which keys still move the focus in a macOS terminal that sends Option+Left and Option+Right as word moves. Verify by a read of `docs/src/content/docs/guides/first-run.md`: the reader learns which keys move the focus and that Ctrl+P and Ctrl+N walk the history as Up and Down do. Covers: none
- [ ] 3.2 Add a change note with `changie new`, as the page contributing/changelog says. The note says that the focus keys moved, that Ctrl+P and Ctrl+N now walk the history, and how a layer brings back the old keys. Make sure that the note is in `.changes/unreleased/`. Verify with `mise run lint:changes`. Covers: none

## 4. The whole workspace

- [ ] 4.1 Run every check of the workspace, and fix each failure that the change causes. Make sure that no test, guide or spec of the change still names Ctrl+N or Ctrl+P as a default focus key. Verify with `mise run check`. Covers: none

## Workflow follow-up

- Run the implementation review, then the suite review, then open the pull request with `Closes #667`.
- After the merge, archive the change and run the tracking audit.
