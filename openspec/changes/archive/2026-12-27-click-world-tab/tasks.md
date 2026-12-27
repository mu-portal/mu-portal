# Tasks

Load the skill `rust-best-practices` before a task changes Rust code. Each test has the name of its scenario in snake case and is in `crates/mu-tui/tests/update.rs`, unless a task says otherwise.

## 1. The click

- [x] 1.1 Move the build of the world tabs into `world_tab_cells`, as D2 says, and let `world_tab_row` use it. Make sure that the row looks as before: the tests and the snapshots that exist pass with no edit. Verify with `cargo nextest run -p mu-tui --locked`. Covers: none
- [x] 1.2 Add the tests of the eight scenarios of the first requirement, and make sure that each one but "A click on the tab of the current world" fails. Then keep the world of the press and switch at the release, as D1 says, and correct the comments of `on_mouse`, `press_left` and `release_left`. Make sure that the tests pass. Verify with `cargo nextest run -p mu-tui --test update --locked`. Covers: A click on a world tab switches to its world
- [x] 1.3 Add the tests of the nine scenarios of the second requirement. Then let `release_left` skip the comparison with the tab under the release for a moment, and make sure that "A release on another tab" and "A tab that moves under the mouse" fail. Make sure that all tests pass after that. Verify with `cargo nextest run -p mu-tui --test update --locked`. Covers: Any other click in the top row switches no world
- [x] 1.4 Say in the guide of the client that a click on a world tab switches to that world. Make sure that the checks of the pages pass. Verify by a read of `docs/src/content/docs/guides/client.md`: a reader learns that a click on a world tab makes that world the current world, and that the switch comes at the release. Covers: none

## 2. The whole change

- [x] 2.1 Add a change note of the kind Added with `changie new`. Make sure that the check of the notes passes. Verify with `mise run lint:changes`. Covers: none
- [x] 2.2 Run every check of the workspace. Make sure that the checks pass. Verify with `mise run check`. Covers: none
