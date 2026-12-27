# Tasks

Load the skill `rust-best-practices` before a task changes Rust code. Each test has the name of its scenario in snake case, unless a task says otherwise. Add each test before the code that it needs, and make sure that it fails first.

## 1. The finder

- [ ] 1.1 Read the current documentation of `linkify` and `url`. If a fact in D2 is wrong, correct it. Then add `crates/mu-model/src/links.rs`, as D1 and D2 say, with `linkify` and `url` as dependencies of `mu-model`, and add both to its row of `ALLOWED_CRATES`. Add the tests of the scenarios of the requirement "Only a safe URL is a link" that need no screen, and the property test `each_target_is_printable_and_short`. Make sure that the tests pass. Verify with `cargo nextest run -p mu-model --locked`. Covers: Only a safe URL is a link
- [ ] 1.2 Make sure that the workspace still has only the edges and crates that it allows. Verify with `cargo nextest run -p mu-cli --test workspace_boundary --locked`. Covers: none

## 2. The link on the screen

- [ ] 2.1 Add the backend `Links<B>` and its table of a frame, as D3 says, and put it into `Screen`. Add the tests `each_draw_closes_its_link` and `no_text_starts_a_link`. Make sure that the tests pass, and that a frame with no link gives the same bytes as before. Verify with `cargo nextest run -p mu-tui --locked`. Covers: none
- [ ] 2.2 Mark the cells of each URL of a line and of the unfinished line, with the `id` of D4. Add the tests of the scenarios of the first two requirements of `output-pane`, and the tests of "Only a safe URL is a link" that need a screen. Then leave the hash out of the `id` for a moment, and make sure that "Another URL in the same cells" fails. Make sure that all tests pass after that. Verify with `cargo nextest run -p mu-tui --locked`. Covers: A URL in a line is a link; A link does not change its line; Only a safe URL is a link; Lines show their source
- [ ] 2.3 Mark the placeholder cells of a picture and the URL of an image line. Add the tests of the two scenarios. Make sure that the tests pass. Verify with `cargo nextest run -p mu-tui --locked`. Covers: A picture is a link to its URL

## 3. The style

- [ ] 3.1 Add the part `link` to the theme, with its built-in value and with no leader. Add the tests of the scenarios "The default of a link" and "A leader on a link". Make sure that the tests pass. Verify with `cargo nextest run -p mu-config -p mu-cli --locked`. Covers: A link has a style
- [ ] 3.2 Put the style of the part under the style of the line, as D5 says. Add the tests of the other scenarios of the requirement "A link has a style". Make sure that the tests pass, with the tests of the requirement "Each part of the chrome has a style". Verify with `cargo nextest run -p mu-tui --locked`. Covers: A link has a style; Each part of the chrome has a style

## 4. The whole change

- [ ] 4.1 Say in the guide of the client how a player opens a link, and add the part `link` to the theme table. Make sure that a reader finds both. Verify by a read of `docs/src/content/docs/guides/client.md`: a reader learns that the terminal opens a link, which key Ghostty and Rex use on macOS, that only `http` and `https` make a link, and how to change the style of a link. Covers: none
- [ ] 4.2 Add a change note of the kind Added with `changie new`. Make sure that the check of the notes passes. Verify with `mise run lint:changes`. Covers: none
- [ ] 4.3 Make sure that every check of the workspace and of the pages passes. Verify with `mise run check` and `mise run docs:check`. Covers: none
