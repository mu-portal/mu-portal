# Tasks

Load the skill `rust-best-practices` before a task changes Rust code. Name each test after its scenario.

## 1. The configuration

- [ ] 1.1 Add `header` and `footer` to the table `quote` by D1, in `crates/mu-core/src/world/layer.rs`, `check.rs`, `quote.rs` and `resolve.rs`, and to `mu world show` in `crates/mu-cli/src/world.rs`. Add the tests of the scenarios to `crates/mu-cli/tests/world_config.rs`, add the two fields to `a_built_in_type_sets_no_wait_and_no_exclude_pattern` in `crates/mu-core/tests/world_config.rs` as a test of their own, and add them to `a_change_of_each_quote_field_is_live` in `crates/mu-core/src/world/mod.rs`. Make sure that the new tests pass, and that `a_game_with_its_own_escape` and `a_character_turns_the_groups_off` pass with no change. Verify with `cargo nextest run -p mu-core -p mu-cli --test world_config --lib --locked`. Covers: The fields of the tables names and quote; The table quote sets how a world takes a quote; A later layer replaces a field of quote; The quote values of the built-in types; The header and the footer of a quote
- [ ] 1.2 Add the two fields to `QuoteValues` in `crates/mu-proto/proto/mu/v1/portal.proto` and to `quote_values` in `crates/mu-server/src/convert.rs` by D2. Add the scenario of `ListWorlds` to `crates/mu-cli/tests/worlds.rs`, with the empty texts in the test of a world with no quote table, and the scenario of the reload to `crates/mu-cli/tests/world_reload.rs`. Make sure that both tests fail when `quote_values` leaves the fields out. Verify with `cargo nextest run -p mu-cli --test worlds --test world_reload --locked`. Covers: ListWorlds gives the quote values of each world; A reload applies the quote values of a changed world
- [ ] 1.3 Update the part "Quotes of the log" of `docs/src/content/docs/guides/configuration.md` by D10. Make sure that the docs build. Verify with `mise run docs:check`. Verify by a read of `docs/src/content/docs/guides/configuration.md`: the reader learns what the header and the footer are, their limits, that each one is a send of its own with the prefix, that the escape table does not apply, how to turn an inherited one off, and what happens on a world with no prefix. Covers: none

## 2. The core

- [ ] 2.1 Add `QuoteEnds`, the field of `QuotePlan` and the argument of `Core::quote` and `Core::quote_plan` by D3, and the texts and the refusals by D4. Give the callers in `crates/mu-tui/src/update.rs` empty ends for now. Add the tests of the scenarios to `crates/mu-model/tests/quote.rs`, give `Case` a header and a footer, and add the property test of I2. Make sure that the tests pass, and that the test of I1 fails when the plan leaves the header out. Verify with `cargo nextest run -p mu-model --locked`. Covers: A quote says its counts before it goes; A quote can have a header and a footer; A header and a footer have limits

## 3. The review step

- [ ] 3.1 Add `Source` by D5 and `drop_row` by D7 to `crates/mu-tui/src/search_view.rs`, and change the text of `search-mark` in `crates/mu-tui/src/registry.rs`. Take Ctrl+T out of `the_keys_of_the_marks_in_the_review_step` in `crates/mu-tui/tests/search_view.rs`, and add the scenarios with no header and no footer there. Make sure that the tests of the marks and of the ranges pass with no change. Verify with `cargo nextest run -p mu-tui --locked`. Covers: A key marks a line of the game; A key drops a row in the review step; A drop selects a marked line; The review step closes with its last marked line; Esc drops an open range and leaves the review step
- [ ] 3.2 Show the header and the footer by D5 and D6, and give them to the core with the plan and the quote. Add the scenarios with a header or a footer to `crates/mu-tui/tests/search_view.rs`, and the tests of I3 and I4. Make sure that the test of I4 fails when `send_quote` takes the texts of the world. Verify with `cargo nextest run -p mu-tui --locked`. Covers: A key opens the review step; The review step names what goes to the game; Enter in the review step sends the quote; The review step moves with the selection; The review step shows the header and the footer; A drop selects a marked line; The review step closes with its last marked line
- [ ] 3.3 Update `docs/src/content/docs/guides/client.md`, `docs/src/content/docs/guides/commands.md` and `docs/src/content/docs/glossary.md` by D10, and compare the description of `search-mark` with the registry. Make sure that the docs build. Verify with `mise run docs:check`. Verify by a read of `docs/src/content/docs/guides/client.md`: the reader learns how to drop a line, a header and a footer in the review step, what is selected after it, what happens after the last line, how to get a row back, and which keys still do nothing there. Verify by a read of `docs/src/content/docs/guides/commands.md`: the reader learns what `search-mark` does in the search view and in the review step. Verify by a read of `docs/src/content/docs/glossary.md`: the reader learns what a quote, its header and its footer are. Covers: none
- [ ] 3.4 Add two change notes with `changie new`: one of the kind `Added` for the header and the footer, and one of the kind `Changed` for Ctrl+T in the review step. Make sure that the notes pass the check. Verify with `PR_TITLE="feat: drop a line and add a header and a footer to a quote" mise run lint:change-note`. Covers: none

## 4. Reviews and checks

- [ ] 4.1 Run the server and the terminal client of the branch with a fake world, on a socket, a journal and a configuration in a temporary directory, and never on the live server. Set a prefix, a header and a footer, mark three lines, drop one, and send. Make sure that the fake world gets the header, the two lines and the footer in this order. Verify with `cargo nextest run -p mu-cli --locked`. Covers: none
- [ ] 4.2 Make sure that every check of the workspace passes. Verify with `mise run check`. Covers: none

## Workflow follow-up

- Run /sb-agent-skills:openspec-review quote-review implementation, then /sb-agent-skills:suite-review, and handle the findings.
- Open the pull request with `Closes #756` and `Closes #757`.
- After `ci-ok` passes, follow the page contributing/review for the label `review-ready`.
- After the merge, archive the change, and run the `tracking-audit` skill.
