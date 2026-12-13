# Tasks

## 1. The patterns of Evennia

- [x] 1.1 Stack the branch on `feat/builtin-line-rules`, and compare the page rule and `names.patterns` in `crates/mu-core/src/world/types/evennia.toml` with D1. Make sure that the forms agree, also after a change to the lower branch. Verify with `gh stack view --json`. Covers: none
- [x] 1.2 Add the two patterns of D1 to `names.patterns` in `crates/mu-core/src/world/types/evennia.toml`, with the tests `mush_pages_of_evennia` and `sent_mush_pages_of_evennia` in `crates/mu-cli/tests/world_config.rs`. The test `names_of_evennia` covers "Lines of Evennia", and `names_of_aresmush` covers "Lines of AresMUSH". Make sure that the new test of the received pages fails without the patterns. Verify with `cargo nextest run -p mu-cli --test world_config --locked`. Covers: The patterns of Evennia and AresMUSH find a sender
- [x] 1.3 Read the guide `configuration.md` as `builtin-line-rules` left it. If it says that a form of the page rule gives no name, correct it. Make sure that each test and lint passes. Verify with `mise run check`. Covers: none
