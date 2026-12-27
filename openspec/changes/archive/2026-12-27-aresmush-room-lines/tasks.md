# Tasks

## 1. The rule

- [x] 1.1 Add the test `room_and_system_lines_of_aresmush` with the lines of the scenario, see it fail, and change the pattern of `mux-channel` in `aresmush.toml`. Verify with `cargo nextest run -p mu-cli --test world_config --locked -E 'test(=room_and_system_lines_of_aresmush)'`. Covers: A default rule finds each channel line
- [x] 1.2 Name the starts that are no channel in the guide. Verify by a read of `docs/src/content/docs/guides/configuration.md`: a player of an AresMUSH game learns that OOC talk, rolls and combat messages stay in `main`, and that a channel with one of these names needs a rule of the player. Covers: none
- [x] 1.3 Add the change note of the kind Fixed, which says that stored lines keep their streams. Verify with `mise run lint:changes`. Covers: none

## 2. Checks

- [x] 2.1 Run every check of the workspace. Verify with `mise run check`. Covers: none
