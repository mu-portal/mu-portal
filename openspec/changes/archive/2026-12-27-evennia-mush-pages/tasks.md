# Tasks

## 1. The patterns

- [x] 1.1 Add the test `mush_forms_of_evennia_are_pages` with the lines of the streams scenario, see it fail, and add `To (…): ` to the rule `mux-page` of `evennia.toml`. Verify with `cargo nextest run -p mu-cli --test world_config --locked -E 'test(=mush_forms_of_evennia_are_pages)'`. Covers: The type evennia takes each page in a MUSH form
- [x] 1.2 Add the test `mush_pages_of_evennia_name_their_persons` with the lines of the two scenarios of persons, see it fail, and add the patterns to `names.pages` of `evennia.toml`. Verify with `cargo nextest run -p mu-cli --test world_config --locked -E 'test(=mush_pages_of_evennia_name_their_persons)'`. Covers: The type evennia takes each page in a MUSH form
- [x] 1.3 Name the new form in the table of page forms of the guide. Verify by a read of `docs/src/content/docs/guides/configuration.md`: a player of an Evennia game learns that `To (…): ` is a page that the player sends. Covers: none
- [x] 1.4 Add the change note of the kind Fixed, which says that stored lines keep their streams. Verify with `mise run lint:changes`. Covers: none

## 2. Checks

- [x] 2.1 Run every check of the workspace. Verify with `mise run check`. Covers: none
