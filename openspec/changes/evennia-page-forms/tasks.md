# Tasks

## 1. The page script and patterns of Evennia

- [ ] 1.1 Rewrite `p ;text` and `page ;text` in `crates/mu-core/src/world/types/evennia/mux-page.lua` as design D1 says, with the tests `pages_with_a_pose_and_no_name_on_evennia` and the property test `any_line_without_an_equals_sign_on_evennia` in `crates/mu-cli/tests/world_input.rs`. Make sure that the test fails before the script changes. Verify with `cargo nextest run -p mu-cli --test world_input --locked`. Covers: Evennia gets a pose to the last accounts paged
- [ ] 1.2 Change `crates/mu-core/src/world/types/evennia.toml` as D2 and D3 say, and add the lines of the scenarios to `mush_pages_of_evennia`, `sent_mush_pages_of_evennia` and `pages_of_evennia` in `crates/mu-cli/tests/world_config.rs`. Make sure that the new lines of `mush_pages_of_evennia` and the `To (…)` line of `pages_of_evennia` fail before the file changes. The `From afar, (…)` line of `pages_of_evennia` and the new line of `sent_mush_pages_of_evennia` already pass, and guard the result. Verify with `cargo nextest run -p mu-cli --test world_config --locked`. Covers: The patterns of Evennia and AresMUSH find a sender; A default rule finds each page
- [ ] 1.3 In `crates/mu-server/tests/live_games.rs`, add the command `p ;'s mux-page-10` after the pages to `admin`. Make sure that the game shows `admin 's mux-page-10`. Verify with `mise run test:games`, which needs Docker. Covers: The commands in their TinyMUX form reach each live game
- [ ] 1.4 In `docs/src/content/docs/guides/configuration.md`, state the new sent form and the page with no name, with no issue number. Make sure that the docs build. Verify with `mise run docs:check`. Covers: none

## 2. The whole check

- [ ] 2.1 Make sure that every check passes. Verify with `mise run check`. Covers: none

## Workflow follow-up

- Open the pull request with `Closes #492` in its body.
- After the merge, archive the change and run the tracking-audit skill.
