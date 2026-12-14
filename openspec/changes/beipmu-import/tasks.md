# Tasks

## 1. The BeipMU parse and plan

- [ ] 1.1 Add `mu_core::import::beipmu`: the tree of D2 and the plan of D3, D4 and D5, with unit tests for each login form, each id, each setting and `a_parse_error_names_only_the_line`. Make sure that the tests pass. Verify with `cargo nextest run -p mu-core --locked -E 'test(beipmu)'`. Covers: The login comes from the connect string; The import takes the connection settings; The import reports what it does not take

## 2. The fields of AddWorld

- [ ] 2.1 Add the fields of D8 to the schema, the request check, the store and the new files, with tests of the server for a new game, an existing game and a bad value. Make sure that `mu world add` writes the same files as before. Verify with `cargo nextest run -p mu-server -p mu-core --locked`. Covers: The import changes no world that exists; The import takes the connection settings

## 3. The certificate check

- [ ] 3.1 Add the check of D6 to `mu_core::tls`, with a test for a trusted, a pinnable, a refused and an unreachable game. Make sure that the pin of a pinnable result connects. Verify with `cargo nextest run -p mu-core --locked -E 'test(certificate)'`. Covers: The import asks before it pins a certificate

## 4. The command

- [ ] 4.1 Add `mu world import beipmu` with `--dry-run` and `--type`, and tests of the built binary for each scenario of the spec, among them `no_output_and_no_file_holds_a_password`, `a_second_import_changes_nothing` and `no_answer_leaves_no_pin`. Make sure that the tests pass. Verify with `cargo nextest run -p mu-cli --locked -E 'binary(world_import)'`. Covers: The import makes one world for each character; The login comes from the connect string; A password goes only to the secret store; The import takes the connection settings; The import asks before it pins a certificate; The import changes no world that exists; The import reports what it does not take; A dry run writes nothing

## 5. Documentation and checks

- [ ] 5.1 Add the import to the configuration guide and the secrets guide, update the importers and TLS decisions, and add the change note. Make sure that the pages name no issue. Verify with `mise run lint:changes`. Covers: none
- [ ] 5.2 Make sure that every check of the workspace passes. Verify with `mise run check`. Covers: none
