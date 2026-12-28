# Tasks

## 1. The list

- [ ] 1.1 Add the test `marks_of_aresmush` with the lines of the scenario "The marks of AresMUSH", see it fail, and add the arm for `]` to `without_mark`. Make sure that the test passes. Verify with `cargo nextest run -p mu-cli --test world_config --locked -E 'test(=marks_of_aresmush)'`. Covers: The names of a page come from each group of the match
- [ ] 1.2 Run the tests of the other types, with the scenario "Aliases and marks" in `aliases_and_marks`. Make sure that no expected value of a test changes. Verify with `cargo nextest run -p mu-cli --test world_config --locked`. Covers: The names of a page come from each group of the match
- [ ] 1.3 Name the square brackets in the guide. Make sure that the guide says what a name of a page list loses. Verify by a read of `docs/src/content/docs/guides/configuration.md`: a person learns that mu removes a mark in square brackets at the end of a name of a page. Covers: none
- [ ] 1.4 Add the change note of the kind Fixed. Make sure that the note passes its check. Verify with `mise run lint:changes`. Covers: none

## 2. Checks

- [ ] 2.1 Run every check of the workspace. Make sure that each one passes. Verify with `mise run check`. Covers: none
