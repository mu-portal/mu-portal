# Tasks

## 1. The BeipMU parse and plan

- [x] 1.1 Add `mu_core::import::beipmu`: the tree of D2 and the plan of D3, D4 and D5, with unit tests for each login form, each setting, `a_parse_error_names_only_the_line`, `a_name_equal_to_the_password_keeps_the_login`, `the_password_guard_edges` (an empty password, a short password that the connect word holds, a password that the line holds twice), `a_placeholder_is_no_password_word`, `the_anti_idle_minutes_at_the_limits` (0, 1, 1440, 1441, a negative and a huge value), `the_host_and_port_at_the_limits` (ports 0, 1, 65535 and 65536, an empty host, an IPv6 literal) and `ids_at_the_limits` (64 and 65 letters, 64 letters twice, only symbols, non-ASCII letters, a leading space, a leading digit). Make sure that the tests pass. Verify with `cargo nextest run -p mu-core --locked -E 'test(beipmu)'`. Covers: The login comes from the connect string; The import takes the connection settings; The import reports what it does not take

## 2. The fields of AddWorld

- [x] 2.1 Add the fields of D8 to the schema, the request check, the store and the new files, with tests of the server for a new game, a bad value, and an existing game with: an equal character set, a character set only from its type and none in the request, `UTF-8` beside `utf-8`, a pin and none in the request, and no pin with a pin in the request. Make sure that `mu world add` writes the same files as before. Verify with `cargo nextest run -p mu-server -p mu-core --locked`. Covers: The import changes no world that exists; The import takes the connection settings

## 3. The certificate check

- [x] 3.1 Add the check of D6 to `mu_core::tls`, with a test for a trusted, a pinnable, a refused and an unreachable game. Include `a_silent_game_times_out`, with a listener that accepts TCP and never answers. Make sure that the pin of a pinnable result connects. Verify with `cargo nextest run -p mu-core --locked -E 'test(certificate)'`. Covers: The import asks before it pins a certificate

## 4. The command

- [x] 4.1 Add `mu world import beipmu` with `--dry-run` and `--type`, and tests of the built binary for each scenario of the spec, among them `no_output_and_no_file_holds_a_password`, `a_second_import_changes_nothing` and `no_answer_leaves_no_pin`. The built binary trusts only the system roots, so the unit test `a_trusted_game_asks_nothing` covers the trusted certificate at the pin step. The unit test `only_y_or_yes_pins` covers `y`, `yes`, both with a line end, `Y`, `YES`, `ye`, `yess`, a leading space, an empty line and the end of input. The test of a server that cannot store runs only off macOS, because macOS always has a store. Make sure that the tests pass. Verify with `cargo nextest run -p mu-cli --locked -E 'binary(world_import) | test(world_import)'`. Covers: The import makes one world for each character; The login comes from the connect string; A password goes only to the secret store; The import takes the connection settings; The import asks before it pins a certificate; The import changes no world that exists; The import reports what it does not take; A dry run writes nothing

## 5. Documentation and checks

- [x] 5.1 Add the import to the configuration guide and the secrets guide, update the importers and TLS decisions, and add the change note. Make sure that the pages name no issue. Verify with `mise run lint:changes`. Covers: none
- [x] 5.2 Make sure that every check of the workspace passes. Verify with `mise run check`. Covers: none
