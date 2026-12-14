---
verdict: approve-with-notes
phase: implementation
reviewed_at: 2026-12-14T15:22:40+00:00
head: 3c9cb36d7ff1c9a1ad1cab99250528267fbdb228
round: 12
next_id: 35
lenses:
  spec-lint: not-applicable
  plan-approach: not-applicable
  plan-fit: not-applicable
  plan-edges: not-applicable
  verify: ok
  second-opinion: not-applicable
---
# Review

## Findings

| id | lens | severity | scope | claim | evidence | action | mark | judge | consequence |
|---|---|---|---|---|---|---|---|---|---|
| R-34 | verify | should-fix | in-change | covered row 'A certificate that no pin can accept' has no verification run | review > not-run — "A certificate that no pin can accept" | run the covering test and record it in verification-runs.txt |  |  | unmet-requirement |

## Repeats

None.

## Accepted

| id | severity | disposition | reason | ticket |
|---|---|---|---|---|
| R-22 | should-fix | accepted | The binary test needs a server with no store, which macOS cannot have; CI runs mise run check on ubuntu-latest, and the unit test of the refusal runs on macOS |  |

## Rounds

| round | phase | kind | head | digest | specs | verdict | new | repeats | regressions | resolved | decision |
|---|---|---|---|---|---|---|---|---|---|---|---|
| 1 | plan | pass | cc7606a5afc591631a9975e653362937a67c41d8 | d1699e29d9eb9afd5c23414a78748bbca2b509a4d006dd44c278c85c1e7dc9a0 | 7d0b495b3579 | changes-requested | 14 | 0 | 0 | 0 |  |
| 2 | plan | check | f2b5714c477149db9929d6724743d26c9d261e5b | a62b54c8b3326dba886995cf552254fd1755e0962166e151c73db3f45c3194d5 | 58995ff78f4a | approve | 0 | 0 | 0 | 0 |  |
| 3 | implementation | pass | 8acf9e75c12128d7706d75e583480a5f57b8eb81 | a62b54c8b3326dba886995cf552254fd1755e0962166e151c73db3f45c3194d5 | 58995ff78f4a | changes-requested | 5 | 0 | 0 | 14 |  |
| 4 | implementation | retry | bf38006b53f73fe4261e07cf0247508b09957790 | 7979c4f31103307ba7f1f4f0b80e8d791b0310c238e693e1423d735822094c15 | 58995ff78f4a | changes-requested | 1 | 0 | 1 | 4 |  |
| 5 | implementation | retry | 3043d1ebec7469933cc1dc78d2d08fb6c8cd42b2 | c075d40f5a47c24d3e937bba65492a3df5480f66a81a7b8c28a61de9cec93bc4 | 58995ff78f4a | changes-requested | 2 | 0 | 1 | 1 | escalated: the operator picks spec, code or test |
| 6 | implementation | pass | 27d2eb98c6144206679957ef93c791de4d8108fb | cd1c067021249669e3d70f4207eda207583e6c8adbb8eabe44819bf6f1166e03 | 58995ff78f4a | changes-requested | 1 | 1 | 1 | 0 | The operator chose a new full pass after the escalation: the code was wrong and aefa5376 fixes it |
| 7 | implementation | retry | 011ad0c7222a3d735f39eb02da77339f5313e31c | e3663b52941ac377fc6370f426b4b1a7ff22387480a9a68948715fc6ba3aa0bd | 58995ff78f4a | changes-requested | 2 | 2 | 0 | 3 |  |
| 8 | implementation | retry | bd47b4763b256fb57476abbd037e8075eca92557 | 04987c397ff578a35d7fb735d9d011797a6ce67c8939710f3623a58fed92d5fd | 58995ff78f4a | changes-requested | 1 | 2 | 0 | 2 | escalated: the operator picks spec, code or test |
| 9 | implementation | pass | 034de5eb43354a12e4828b595dd5e1e41d54185e | 04987c397ff578a35d7fb735d9d011797a6ce67c8939710f3623a58fed92d5fd | 58995ff78f4a | changes-requested | 2 | 0 | 0 | 1 | Round 8 escalated: the code was wrong, abc5ba1a fixes it, and the operator asked for full passes after an escalation |
| 10 | implementation | retry | 1bd8bd1d2ffd3ec97fe46268010c13f1c1c99e6c | 04987c397ff578a35d7fb735d9d011797a6ce67c8939710f3623a58fed92d5fd | 58995ff78f4a | approve | 0 | 0 | 0 | 2 |  |
| 11 | implementation | pass | 60032919cd0e0364b2d6a1a675ba485b3af8c830 | 80961801148e8040ad7a4fa1202071db3f05691af218613a140775bd6883d25f | 58995ff78f4a | changes-requested | 2 | 0 | 0 | 0 | The suite review led to code changes in 60032919 after the approved round 10, including a narrower form 1 login |
| 12 | implementation | retry | 3c9cb36d7ff1c9a1ad1cab99250528267fbdb228 | 2633c6ef1493ea8ad991ad1a5ee84867cf3ea9d034ae1b886ebe84582e27d655 | 58995ff78f4a | approve-with-notes | 1 | 0 | 0 | 2 |  |

## Judge

judge: 0 questions, 0.000 USD

## Requirements

| requirement | grade | evidence | reason | round |
|---|---|---|---|---|
| The import makes one world for each character | MET | crates/mu-core/src/import/beipmu.rs:269 — "let game = part(name, "game", "g-", games);"; crates/mu-cli/tests/world_import.rs:206 — "holds(&stdout(&output), &[&format!("{id}: added")]);"; crates/mu-cli/tests/world_import.rs:130 — "assert_eq!(stdout(&output), "alpha-mush/aria: added\\n");" |  | 11 |
| The login comes from the connect string | MET | crates/mu-core/src/import/beipmu.rs:493 — ".replace("%NAME%", "{login}")"; crates/mu-core/src/import/beipmu.rs:568 — "template: format!("{verb} {login} {{password}}"),"; crates/mu-cli/tests/world_import.rs:153 — "logs_in(&server, &game, "alpha-mush/aria", "connect Aria made-up-pw").await;"; crates/mu-core/src/import/beipmu/tests.rs:132 — "login("connect %NAME% %PASSWORD% made-up-pw", "made-up-pw")," |  | 11 |
| A password goes only to the secret store | MET | crates/mu-cli/src/world_import.rs:332 — "password: Some(LoginPassword::Given(login.password.expose().to_owned())),"; crates/mu-cli/src/world_import.rs:224 — "let refusal = cannot_store(store).filter(\|_\| added.iter().any(\|world\| world.login.is_some()));"; crates/mu-cli/tests/world_import.rs:151 — "assert!(!text.contains(PASSWORD), "{text}");"; crates/mu-cli/src/world_import.rs:385 — "refusal.ends_with("no store; nothing is imported")," |  | 11 |
| The import takes the connection settings | MET | crates/mu-core/src/import/beipmu.rs:259 — "Some(set) if set.eq_ignore_ascii_case("UTF8") => "utf-8","; crates/mu-core/src/world/new_files.rs:220 — "fields.insert("mode".to_owned(), Value::String("idle".to_owned()));"; crates/mu-cli/tests/world_import.rs:237 — ""mode = \\"idle\\"","; crates/mu-core/src/import/beipmu/tests.rs:231 — "assert!(plan.notes.contains(&Note::AntiIdle { world }), "{fields}");" |  | 11 |
| The import asks before it pins a certificate | MET | crates/mu-cli/src/world_import.rs:274 — ""{name}: its SHA-256 fingerprint is {fingerprint}. Compare it with the \\"; crates/mu-cli/src/world_import.rs:279 — "Ok(line) => line == "y" \|\| line == "yes","; crates/mu-cli/src/world_import.rs:251 — "let name = format!("{game} ({})", host_port(host, port));"; crates/mu-cli/src/world_import.rs:239 — ".filter(\|world\| world.tls && new.contains(world.id.game()))"; crates/mu-core/src/tls.rs:300 — "Ok(_) => CertificateCheck::Pinnable { fingerprint, cause },"; crates/mu-core/src/tls.rs:307 — "tokio::time::timeout(timeout, check)"; crates/mu-cli/tests/world_import.rs:433 — "holds(&stderr(&output), &[&fingerprint, &address]);"; crates/mu-cli/tests/world_import.rs:434 — "assert_eq!(stderr(&output).matches("Type y or yes").count(), 1);"; crates/mu-cli/tests/world_import.rs:451 — "holds(&stderr(&output), &["cannot connect until you pin"]);"; crates/mu-cli/src/world_import.rs:367 — "for input in ["", "\\n", "n\\n", "Y\\n", "YES\\n", "ye\\n", "yess\\n", " yes\\n"] {"; crates/mu-core/tests/tls.rs:439 — "matches!(&found, CertificateCheck::Unreached(text) if text.contains("no answer"))," |  | 12 |
| The import changes no world that exists | MET | crates/mu-cli/src/world_import.rs:175 — "listed.contains(world.id.as_str()) \|\| there(&character_path(&world.id))"; crates/mu-cli/src/world_import.rs:185 — "!listed_games.contains(world.id.game()) && !there(&game_path(&world.id))"; crates/mu-cli/tests/world_import.rs:261 — "assert_eq!(stdout(&output), "alpha-mush/aria: exists, not changed\\n");"; crates/mu-cli/tests/world_import.rs:291 — "!stderr(&output).contains("Type y or yes")," |  | 11 |
| The import reports what it does not take | MET | crates/mu-cli/src/world_import.rs:118 — "warn(&format!("not imported: {}", counts.join(", ")));"; crates/mu-cli/tests/world_import.rs:353 — "holds(&stderr(&output), &["2 triggers", "1 alias", "1 puppet"]);" |  | 11 |
| A dry run writes nothing | MET | crates/mu-cli/src/world_import.rs:79 — "if args.dry_run {"; crates/mu-cli/tests/world_import.rs:396 — ""alpha-mush/aria: mux.example.org:4201, login\\n"" |  | 11 |

## Coverage matrix

| scenario | covered by | status | verified | added |
|---|---|---|---|---|
| The base file | crates/mu-cli/tests/world_import.rs: no_output_and_no_file_holds_a_password | covered | pass | 11 |
| Two characters of one server | crates/mu-cli/tests/world_import.rs: each_setting_of_a_server_and_a_character | covered | pass | 11 |
| Another type | crates/mu-cli/tests/world_import.rs: each_setting_of_a_server_and_a_character | covered | pass | 11 |
| Names that are no ids | crates/mu-cli/tests/world_import.rs: each_setting_of_a_server_and_a_character | covered | pass | 11 |
| A long name and a name with no letter | crates/mu-core/src/import/beipmu/tests.rs: ids_at_the_limits | covered | pass | 11 |
| A server with no character | crates/mu-cli/tests/world_import.rs: each_setting_of_a_server_and_a_character | covered | pass | 11 |
| A host that the import cannot use | crates/mu-cli/tests/world_import.rs: each_setting_of_a_server_and_a_character; crates/mu-core/src/import/beipmu/tests.rs: the_host_and_port_at_the_limits | covered | pass | 11 |
| A template with placeholders | crates/mu-cli/tests/world_import.rs: no_output_and_no_file_holds_a_password | covered | pass | 11 |
| A password in the connect string | crates/mu-core/src/import/beipmu/tests.rs: a_login_of_three_words_gives_its_password | covered | pass | 11 |
| A name with a space | crates/mu-core/src/import/beipmu/tests.rs: a_quoted_name_keeps_its_quotes_in_the_template; crates/mu-cli/tests/world_import.rs: each_setting_of_a_server_and_a_character | covered | pass | 11 |
| A delayed login | crates/mu-core/src/import/beipmu/tests.rs: a_delay_around_the_login_is_noted; crates/mu-cli/tests/world_import.rs: each_setting_of_a_server_and_a_character | covered | pass | 11 |
| More lines than the login | crates/mu-core/src/import/beipmu/tests.rs: a_line_after_the_login_is_counted; crates/mu-cli/tests/world_import.rs: each_setting_of_a_server_and_a_character | covered | pass | 11 |
| A login with no password | crates/mu-cli/tests/world_import.rs: each_setting_of_a_server_and_a_character | covered | pass | 11 |
| A guest login | crates/mu-core/src/import/beipmu/tests.rs: a_name_equal_to_the_password_keeps_the_login | covered | pass | 11 |
| A password that the line holds twice | crates/mu-core/src/import/beipmu/tests.rs: the_password_guard_edges | covered | pass | 11 |
| A connect string that the import does not know | crates/mu-cli/tests/world_import.rs: each_setting_of_a_server_and_a_character | covered | pass | 11 |
| A placeholder with no password | crates/mu-core/src/import/beipmu/tests.rs: a_placeholder_is_no_password_word | covered | pass | 11 |
| The files hold a reference | crates/mu-cli/tests/world_import.rs: no_output_and_no_file_holds_a_password | covered | pass | 11 |
| A server that cannot store | crates/mu-cli/src/world_import.rs: tests::a_server_with_no_store_takes_no_password | covered | pass | 11 |
| A password that the server refuses | crates/mu-cli/tests/world_import.rs: a_password_that_the_server_refuses_leaves_the_other_worlds | covered | pass | 11 |
| A file that the import cannot parse | crates/mu-cli/tests/world_import.rs: a_file_that_does_not_parse_writes_nothing | covered | pass | 11 |
| TLS | crates/mu-cli/tests/world_import.rs: a_yes_pins_the_certificate_and_the_world_connects | covered | pass | 11 |
| The character set | crates/mu-cli/tests/world_import.rs: each_setting_of_a_server_and_a_character; a_dry_run_reaches_no_server_and_writes_nothing | covered | pass | 11 |
| A character set that mu cannot use | crates/mu-cli/tests/world_import.rs: each_setting_of_a_server_and_a_character | covered | pass | 11 |
| The anti-idle line | crates/mu-cli/tests/world_import.rs: each_setting_of_a_server_and_a_character | covered | pass | 11 |
| An anti-idle line that mu cannot use | crates/mu-core/src/import/beipmu/tests.rs: an_anti_idle_line_that_is_no_line_is_not_imported | covered | pass | 11 |
| The limits of the anti-idle time | crates/mu-core/src/import/beipmu/tests.rs: the_anti_idle_minutes_at_the_limits | covered | pass | 11 |
| Connect at start | crates/mu-cli/tests/world_import.rs: each_setting_of_a_server_and_a_character | covered | pass | 11 |
| The user says yes | crates/mu-cli/tests/world_import.rs: a_yes_pins_the_certificate_and_the_world_connects | covered | pass | 12 |
| The user says no | crates/mu-cli/tests/world_import.rs: no_answer_leaves_no_pin; crates/mu-cli/src/world_import.rs: tests::only_y_or_yes_pins | covered | pass | 12 |
| A certificate that the roots accept | crates/mu-cli/src/world_import.rs: tests::a_trusted_game_asks_nothing; crates/mu-core/tests/tls.rs: certificate_check::a_trusted_certificate_needs_no_pin | covered | pass | 12 |
| Two characters of one game | crates/mu-cli/tests/world_import.rs: a_yes_pins_the_certificate_and_the_world_connects | covered | pass | 12 |
| A certificate that no pin can accept | crates/mu-cli/tests/world_import.rs: a_certificate_of_another_name_is_not_asked; crates/mu-core/tests/tls.rs: certificate_check::a_certificate_of_another_name_is_refused_with_no_pin | covered | not-run | 12 |
| A game that does not answer | crates/mu-cli/tests/world_import.rs: a_tls_game_that_does_not_answer_is_added_unchecked; crates/mu-core/tests/tls.rs: certificate_check::a_silent_game_times_out | covered | pass | 12 |
| A second import | crates/mu-cli/tests/world_import.rs: a_second_import_changes_nothing | covered | pass | 11 |
| A game that exists with its own settings | crates/mu-cli/tests/world_import.rs: a_game_that_exists_keeps_its_settings; a_tls_game_that_exists_asks_no_pin | covered | pass | 11 |
| A game that exists with another address | crates/mu-cli/tests/world_import.rs: a_game_that_exists_with_another_address_takes_no_world | covered | pass | 11 |
| Counts | crates/mu-cli/tests/world_import.rs: what_the_import_leaves_is_counted | covered | pass | 11 |
| The plan of the base file | crates/mu-cli/tests/world_import.rs: a_dry_run_reaches_no_server_and_writes_nothing | covered | pass | 11 |

### Not run

- A certificate that no pin can accept: no verification run names certificate_check::a_certificate_of_another_name_is_refused_with_no_pin

## Verification runs

- exit 0: `cargo nextest run -p mu-core --locked -E 'test(beipmu)'`
- exit 0: `cargo nextest run -p mu-server -p mu-core --locked`
- exit 0: `cargo nextest run -p mu-core --locked -E 'test(certificate)'`
- exit 0: `cargo nextest run -p mu-cli --locked -E 'binary(world_import) | test(world_import)'`
- exit 0: `mise run lint:changes`
- exit 0: `mise run check`
- exit 0: `cargo nextest run -p mu-cli --locked -E 'test(/(^|::)no_output_and_no_file_holds_a_password$/)'`
- exit 0: `cargo nextest run -p mu-cli --locked -E 'test(/(^|::)each_setting_of_a_server_and_a_character$/)'`
- exit 0: `cargo nextest run -p mu-core --locked -E 'test(/(^|::)ids_at_the_limits$/)'`
- exit 0: `cargo nextest run -p mu-core --locked -E 'test(/(^|::)the_host_and_port_at_the_limits$/)'`
- exit 0: `cargo nextest run -p mu-core --locked -E 'test(/(^|::)a_login_of_three_words_gives_its_password$/)'`
- exit 0: `cargo nextest run -p mu-core --locked -E 'test(/(^|::)a_quoted_name_keeps_its_quotes_in_the_template$/)'`
- exit 0: `cargo nextest run -p mu-core --locked -E 'test(/(^|::)a_delay_around_the_login_is_noted$/)'`
- exit 0: `cargo nextest run -p mu-core --locked -E 'test(/(^|::)a_name_equal_to_the_password_keeps_the_login$/)'`
- exit 0: `cargo nextest run -p mu-core --locked -E 'test(/(^|::)the_password_guard_edges$/)'`
- exit 0: `cargo nextest run -p mu-core --locked -E 'test(/(^|::)a_placeholder_is_no_password_word$/)'`
- exit 0: `cargo nextest run -p mu-cli --locked -E 'test(/(^|::)a_server_with_no_store_takes_no_password$/)'`
- exit 0: `cargo nextest run -p mu-cli --locked -E 'test(/(^|::)a_password_that_the_server_refuses_leaves_the_other_worlds$/)'`
- exit 0: `cargo nextest run -p mu-cli --locked -E 'test(/(^|::)a_file_that_does_not_parse_writes_nothing$/)'`
- exit 0: `cargo nextest run -p mu-core --locked -E 'test(/(^|::)a_parse_error_names_only_the_line$/)'`
- exit 0: `cargo nextest run -p mu-cli --locked -E 'test(/(^|::)a_yes_pins_the_certificate_and_the_world_connects$/)'`
- exit 0: `cargo nextest run -p mu-cli --locked -E 'test(/(^|::)a_dry_run_reaches_no_server_and_writes_nothing$/)'`
- exit 0: `cargo nextest run -p mu-core --locked -E 'test(/(^|::)an_anti_idle_line_that_is_no_line_is_not_imported$/)'`
- exit 0: `cargo nextest run -p mu-core --locked -E 'test(/(^|::)the_anti_idle_minutes_at_the_limits$/)'`
- exit 0: `cargo nextest run -p mu-cli --locked -E 'test(/(^|::)no_answer_leaves_no_pin$/)'`
- exit 0: `cargo nextest run -p mu-cli --locked -E 'test(/(^|::)only_y_or_yes_pins$/)'`
- exit 0: `cargo nextest run -p mu-cli --locked -E 'test(/(^|::)a_trusted_game_asks_nothing$/)'`
- exit 0: `cargo nextest run -p mu-core --locked -E 'test(/(^|::)a_trusted_certificate_needs_no_pin$/)'`
- exit 0: `cargo nextest run -p mu-cli --locked -E 'test(/(^|::)a_certificate_of_another_name_is_not_asked$/)'`
- exit 0: `cargo nextest run -p mu-cli --locked -E 'test(/(^|::)a_tls_game_that_does_not_answer_is_added_unchecked$/)'`
- exit 0: `cargo nextest run -p mu-core --locked -E 'test(/(^|::)a_silent_game_times_out$/)'`
- exit 0: `cargo nextest run -p mu-cli --locked -E 'test(/(^|::)a_second_import_changes_nothing$/)'`
- exit 0: `cargo nextest run -p mu-cli --locked -E 'test(/(^|::)a_game_that_exists_keeps_its_settings$/)'`
- exit 0: `cargo nextest run -p mu-cli --locked -E 'test(/(^|::)a_game_that_exists_with_another_address_takes_no_world$/)'`
- exit 0: `cargo nextest run -p mu-cli --locked -E 'test(/(^|::)what_the_import_leaves_is_counted$/)'`
- exit 0: `cargo nextest run -p mu-cli --locked -E 'test(=world_import::tests::only_y_or_yes_pins)'`
- exit 0: `cargo nextest run -p mu-cli --locked -E 'test(=world_import::tests::a_trusted_game_asks_nothing)'`
- exit 0: `cargo nextest run -p mu-cli --locked -E 'test(=world_import::tests::a_server_with_no_store_takes_no_password)'`
- exit 0: `cargo nextest run -p mu-core --locked -E 'test(=certificate_check::a_trusted_certificate_needs_no_pin)'`
- exit 0: `cargo nextest run -p mu-core --locked -E 'test(=certificate_check::a_silent_game_times_out)'`
- exit 0: `cargo nextest run -p mu-core --locked -E 'test(/(^|::)a_line_after_the_login_is_counted$/)'`
- exit 0: `cargo nextest run -p mu-core --locked -E 'test(/(^|::)a_connect_string_that_is_no_login_gives_no_login$/)'`
- exit 0: `cargo nextest run -p mu-cli --locked -E 'test(/(^|::)a_tls_game_that_exists_asks_no_pin$/)'`
- exit 0: `cargo nextest run -p mu-core --locked -E 'test(/(^|::)a_tls_value_that_is_no_flag_gives_no_world$/)'`
- exit 0: `cargo nextest run -p mu-core --locked -E 'test(/(^|::)a_character_with_no_name_gives_no_login$/)'`

## Dropped

None.

## Lens notes

- verify: R-32 and R-33: the yes test now builds the address from the listening port and asserts it on stderr (crates/mu-cli/tests/world_import.rs:432-433). The cause text of fallback_cause holds no host or port, so only the name of pin_step puts the address on stderr; a wrong or missing port fails the test.
- verify: The 10 seconds of the scenario 'A game that does not answer' is the constant CHECK_TIMEOUT that pins() passes at crates/mu-cli/src/world_import.rs:250; a_silent_game_times_out proves the timeout path with 200 ms, and no test pins the value 10. A test of the literal would only compare a constant with itself, so this is no finding.

## Ledger

| id | first | last | severity | scope | consequence | location | disposition | basis | fixed_after | override | judge | claim |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| R-1 | 1 | 3 | blocker | in-change | unmet-requirement | ["artifact",[".openspec.yaml","goal"],"The design covers both connections and rules or triggers."] | resolved | resolved in round 3 from fixed 0520591e59a59825efe701dc6b0ed3b58e755c39 | 1 |  | severity? should-fix 0.83 | The goal asks the design to cover rules or triggers as well as connections. No requirement and no decision says how a BeipMU trigger or alias becomes a mu rule. The design only promises a parse that a later change can use. |
| R-2 | 1 | 3 | blocker | in-change | unmet-requirement | ["artifact",["specs/world-import/spec.md","Scenario: Names that are no ids"],"**THEN** the games are `alpha-mush`, `alpha-mush-2` and `g-4-winds`"] | resolved | resolved in round 3 from fixed 0520591e59a59825efe701dc6b0ed3b58e755c39 | 1 |  |  | The scenario expects the game id `g-4-winds`, but no decision states the id rule. The proposal's rule turns `4 Winds` into `4-winds`, which is no id part because a part must start with a letter. No artifact creates the `g-` prefix. |
| R-3 | 1 | 3 | should-fix | in-change | wrong-behaviour | ["artifact",["design.md","D4: A login needs a password that the import can separate"],"A template that holds the password text is refused too."] | resolved | resolved in round 3 from fixed 0520591e59a59825efe701dc6b0ed3b58e755c39 | 1 |  | severity? blocker 0.69 | ped-1: I1 is guarded only on the template. The login name and the world id are written to files and to stdout, and nothing refuses them when they hold the password text, as in `connect guest guest`.; ped-2: The D4 test for a template that holds the password has no edge values. An empty `Password` is held by every text, and a short password such as `pass` or `co` is held by the placeholders or the connect word, so a valid login is refused. |
| R-4 | 1 | 3 | should-fix | in-change | unmet-requirement | ["artifact",["design.md","D4: A login needs a password that the import can separate"],"name (a word, a quoted name or `%NAME%`) and a password word"] | resolved | resolved in round 3 from fixed 0520591e59a59825efe701dc6b0ed3b58e755c39 | 1 |  |  | D4 form 2 accepts any third word as the password, so `connect %NAME% %PASSWORD%` with no `Password` fails form 1 and then matches form 2 with the literal `%PASSWORD%` as the password. The scenario wants no login. |
| R-5 | 1 | 3 | should-fix | in-change | wrong-behaviour | ["artifact",["proposal.md","What Changes"],"BeipMU minutes become `anti_idle.seconds`, from 60 to 86400"] | resolved | resolved in round 3 from fixed 0520591e59a59825efe701dc6b0ed3b58e755c39 | 1 |  | severity? blocker 0.77 | The proposal bounds the anti-idle seconds to 60 to 86400, but no scenario or task says what `IdleTimeout=0`, `1441`, a negative or a huge value does. The server check refuses 0 and 86460, so the whole world fails to add, and minutes times 60 can overflow a u32. |
| R-6 | 1 | 3 | should-fix | in-change | wrong-behaviour | ["artifact",["specs/world-import/spec.md","Scenario: A host that the import cannot use"],"a server has a `Host` with no port, or with a scheme such as `yarn://`"] | resolved | resolved in round 3 from fixed 0520591e59a59825efe701dc6b0ed3b58e755c39 | 1 |  |  | The host parse is tested only for a missing port and a scheme. Port 0 passes a u16 parse and is then refused by the server as a failed add, and 65536, an empty host and an IPv6 literal have no planned result. |
| R-7 | 1 | 3 | should-fix | in-change | wrong-behaviour | ["artifact",["proposal.md","What Changes"],"Only `y` or `yes` pins. Each other answer, and the end of stdin, leaves no pin"] | resolved | resolved in round 3 from fixed 0520591e59a59825efe701dc6b0ed3b58e755c39 | 1 |  |  | I4 is tested with `y`, `n` and the end of stdin only. Near-miss answers such as `Y`, `ye`, `yess`, ` yes` and `yes\\r\\n` have no test, and on a terminal the reused `password::ask` asks twice with no echo. |
| R-8 | 1 | 3 | should-fix | in-change | wrong-behaviour | ["path","crates/mu-config/src/world_id.rs",61] | resolved | resolved in round 3 from fixed 0520591e59a59825efe701dc6b0ed3b58e755c39 | 1 |  |  | The id rule has no limit test. A name of 63 or 64 characters plus `-2` passes 64, a name of only symbols or non-ASCII letters maps to an empty or leading-dash part, and the `g-` prefix is stated for a game but not for a character. |
| R-9 | 1 | 3 | should-fix | in-change | wrong-behaviour | ["artifact",["design.md","D8: AddWorld takes the settings as optional fields"],"equal its values, as `host` does."] | resolved | resolved in round 3 from fixed 0520591e59a59825efe701dc6b0ed3b58e755c39 | 1 |  |  | The existing-game test of task 2.1 names no side of the D8 equality. The import always sends `extends` and a `charset`, so a game made by `mu world add` with no charset (tinymux gives utf-8) or with `--type pennmush` refuses each imported character of a server with no `Encoding`. |
| R-10 | 1 | 3 | should-fix | in-change | unmet-requirement | ["artifact",["specs/world-import/spec.md","Scenario: A certificate that the roots accept"],"the import asks nothing and writes no pin"] | resolved | resolved in round 3 from fixed 0520591e59a59825efe701dc6b0ed3b58e755c39 | 1 |  |  | Task 4.1 promises a binary test for a certificate that the roots accept, but the built binary trusts only the system roots, which trust no test certificate. Task 3.1 proves only the check's result, not that the command asks nothing and writes no pin. |
| R-11 | 1 | 3 | should-fix | in-change | drift | ["artifact",["design.md","Reuse"],"the calls, the store check and the report of `crates/mu-cli/src/world.rs`"] | resolved | resolved in round 3 from fixed 0520591e59a59825efe701dc6b0ed3b58e755c39 | 1 |  |  | world_import.rs is to follow the store check of world.rs, which is inline in the private fn add and cannot be called, so the new module gets a second copy of it. |
| R-12 | 1 | 3 | should-fix | in-change | wrong-behaviour | ["artifact",["design.md","D6: The command checks the certificate and asks"],"The command reads the answer from stdin, as `mu world password` reads a password."] | resolved | resolved in round 3 from fixed 0520591e59a59825efe701dc6b0ed3b58e755c39 | 1 |  |  | The yes/no read is planned as the password read, which on a terminal asks twice with no echo; the fitting helper is the private one-line reader first_line. |
| R-13 | 1 | 3 | should-fix | in-change | wrong-behaviour | ["artifact",["design.md","Reuse"],"`crates/mu-core/src/import/beipmu.rs` (new): the value checks of `crates/mu-core/src/world/check.rs`."] | resolved | resolved in round 3 from fixed 0520591e59a59825efe701dc6b0ed3b58e755c39 | 1 |  |  | The import makes world ids but the plan names no existing id rule; a long server or character name gives a part over the 64-character limit that WorldId refuses. |
| R-14 | 1 | 3 | suggestion | in-change |  | ["artifact",["design.md","D6: The command checks the certificate and asks"],"For each TLS game that has a world to add, the command connects one time"] | resolved | resolved in round 3 from fixed 0520591e59a59825efe701dc6b0ed3b58e755c39 | 1 |  | severity? should-fix 0.67 | The D6 check has no timeout. `open_tcp` leaves the timeout to its caller, so a TLS game that drops packets or never ends the handshake stops the import. The planned test covers only a closed port, which fails at once. |
| R-15 | 3 | 4 | blocker | in-change | unmet-requirement | ["path","crates/mu-core/src/import/beipmu.rs",307] | resolved | resolved in round 4 from fixed 6d05375ed8666b854c9924d00b90ae740d9d5ef9 | 3 |  |  | The plan drops a template that equals DEFAULT_LOGIN_TEMPLATE, so the character file holds no template and the world inherits the login.template of its type or game file. Example: `--type mytype` where types/mytype.toml sets `[login] template = "login {login} {password}"`, or an existing game file with its own `[login] template`. The BeipMU line `connect %NAME% %PASSWORD%` then becomes `login Aria made-up-pw`, so the world sends the wrong login. |
| R-16 | 3 | 4 | blocker | in-change | unmet-requirement | ["artifact",["review","verification-failed"],"A server that cannot store: crates/mu-cli/tests/world_import.rs: a_server_that_cannot_store_takes_nothing"] | resolved | resolved in round 4 from fixed 6d05375ed8666b854c9924d00b90ae740d9d5ef9 | 3 |  |  | partial row 'A server that cannot store' failed its verification run |
| R-17 | 3 | 8 | blocker | in-change | unmet-requirement | ["artifact",["review","requirement"],"The login comes from the connect string"] | resolved | resolved in round 4 from fixed 6d05375ed8666b854c9924d00b90ae740d9d5ef9 | 3 |  |  | the requirement 'The login comes from the connect string' is PARTIAL: "the import SHALL write its login name and its login template": with --type of a user type, or an existing game, that sets another login.template, the import writes no template for `connect %NAME% %PASSWORD%`, and the world logs in with the inherited template instead (ver-1). |
| R-18 | 3 | 7 | blocker | in-change | unmet-requirement | ["artifact",["review","requirement"],"A password goes only to the secret store"] | resolved | resolved in round 7 from fixed aefa53764d3bac31a003a2495bba796a4ea01470 | 5 |  |  | the requirement 'A password goes only to the secret store' is PARTIAL: The code holds for each scenario. The scenario 'A server that cannot store' has one test, compiled only off macOS, and the verification runs ran on a darwin host, so no recorded run passed a test of it. A recorded Linux run of world_import, or a way to run the test on macOS, closes the gap. |
| R-19 | 3 | 4 | blocker | in-change | unmet-requirement | ["artifact",["review","requirement"],"The import takes the connection settings"] | resolved | resolved in round 4 from fixed 6d05375ed8666b854c9924d00b90ae740d9d5ef9 | 3 |  |  | the requirement 'The import takes the connection settings' is PARTIAL: The code holds. The scenario 'An anti-idle line that mu cannot use' names an empty IdleString or a line break, and only the line break has a test. Removing the empty check makes IdleString="" send an empty command, which the server refuses, and no test fails. Add the empty case to the unit test, with the AntiIdle note asserted. |
| R-20 | 4 | 5 | blocker | in-change | wrong-behaviour | ["path","crates/mu-core/src/import/beipmu.rs",433] | resolved | resolved in round 5 from fixed 22cb8a3ec819c70d49f4a5b5a241d6bf5461c066 | 4 |  |  | The guard of a form 1 line checks each word apart, so a password with a space, a tab or a quote that the line also holds is not found. Input: Password="pass word" and Connect="connect %NAME% %PASSWORD% pass word". The words are pass and word, neither holds the password, so the plan gives the template `connect {login} {password} pass word`, and the server writes the password text into characters/<game>/<character>.toml. |
| R-21 | 5 | 7 | blocker | in-change | wrong-behaviour | ["path","crates/mu-core/src/import/beipmu.rs",436] | resolved | resolved in round 7 from fixed aefa53764d3bac31a003a2495bba796a4ea01470 | 5 |  |  | The new form 1 guard leaves out the first word up to a space, a tab or a quote. A line with no such separator is one first word, so a password after the placeholders is not checked. Input: the character password is the text P of the base file, and the connect string is connect,%NAME%,%PASSWORD%,P with P written out. split_once finds no separator, the rest is empty, the guard passes, and the template connect,{login},{password},P passes check_login (it holds {password} and no line break), so the server writes P into characters/alpha-mush/aria.toml. |
| R-22 | 5 | 8 | should-fix | in-change | unmet-requirement | ["artifact",["review","not-run"],"A server that cannot store"] | accepted | ticket: none; reason: The binary test needs a server with no store, which macOS cannot have; CI runs mise run check on ubuntu-latest, and the unit test of the refusal runs on macOS | 5 |  |  | covered row 'A server that cannot store' has no verification run |
| R-23 | 6 | 7 | blocker | in-change | unmet-requirement | ["path","crates/mu-core/src/import/beipmu.rs",291] | resolved | resolved in round 7 from fixed 09a71a88ea8578512719e757681181d556b5f518 | 6 |  | severity? should-fix 0.64 | When the form 1 path gives no login (the character stores none, or the guard finds the stored text in the line), login() falls back to three_words, which refuses a name word only when it is a whole %...% token. A name word that holds %PASSWORD% with other text passes. Input A: the connect string `connect x%PASSWORD% y` and nothing stored gives a login whose name is x%PASSWORD%, where the scenario 'A placeholder with no password' wants no login. Input B: the connect string `connect x%PASSWORD% W`, where W is the stored text of the base file, gives a login, where 'A password that the line holds twice' wants no login. The world then sends the literal placeholder to the game. |
| R-27 | 7 | 8 | blocker | in-change | wrong-behaviour | ["path","crates/mu-core/src/import/beipmu.rs",507] | resolved | resolved in round 8 from fixed eccc5d1395f45a29018dd95fcfa30c886a8c4ef9 | 7 |  | severity? should-fix 0.65 | three_words refuses a name word only when the whole word is a %...% token, and a password word only when it is a whole placeholder. A word that holds %NAME% with other text passes as literal text. Input: the connect string connect x%NAME% literal-pw gives the login name x%NAME%, where BeipMU sends xAria. Input: the connect string connect Aria pw%NAME% stores pw%NAME% as the secret, where BeipMU sends pwAria. The world sends the literal placeholder, so it logs in with the wrong name or secret. |
| R-28 | 7 | 8 | blocker | in-change | unmet-requirement | ["path","crates/mu-core/src/import/beipmu.rs",470] | resolved | resolved in round 8 from fixed eccc5d1395f45a29018dd95fcfa30c886a8c4ef9 | 7 |  |  | ver-2: The second clause of the form 1 guard refuses a secret with a % whenever the line with its placeholders still holds it, so a secret that is a part of a placeholder gives no login. Input: the base connect string with the stored secret WORD% (or %PASS, or E%): rest holds WORD% inside %PASSWORD%, the guard returns None, and the world logs in by hand, though the template connect {login} {password} holds no secret text. D4 checks the line with the placeholders out.; ver-3: The form 1 guard checks the line, not the template that it writes, so a secret that holds the text {login} or {password} reaches the character file. Input: the base connect string with the stored secret {password} in braces: plain does not hold it, it has no %, and the template connect {login} {password} that the server writes into characters/alpha-mush/aria.toml holds the secret text. Also the secret x{login} with the line connect x%NAME% %PASSWORD%. |
| R-29 | 8 | 9 | blocker | in-change | unmet-requirement | ["path","crates/mu-core/src/import/beipmu.rs",472] | resolved | resolved in round 9 from fixed abc5ba1a699f03071e6ab5f3902bc1f21985fda2 | 8 |  |  | holds_password takes the run of ASCII letters at the start of the template as the connect word, so a first word that only starts with a connect word loses that start before the check. Input: the stored password of the character is the word ch4ng3me, and the connect string is that same word followed by a space and %PASSWORD%. The template is that word, a space and {password}. The verb is ch, because the scan stops at the digit 4, so rest holds only 4ng3me and the placeholder, and the guard passes. check_login passes too, so the plan gives a login whose template, written to characters/alpha-mush/aria.toml, holds the password text. The scenario 'A password that the line holds twice' wants no login, and D4 says a line with no connect word counts as a whole. A stored password co-op1 with a connect string that starts with co-op1 fails the same way (verb co). |
| R-30 | 9 | 10 | blocker | in-change | false-test | ["path","crates/mu-cli/tests/world_import.rs",271] | resolved | resolved in round 10 from fixed 58241732a426780ca70eed7d8e40040744088713 | 9 |  | severity? should-fix 0.65 | The only test of the scenario 'A game that exists with its own settings' imports a server with no TLS and asserts nothing on stderr. pins() asks only for a TLS game, so the test still passes when the D7 check new.contains(world.id.game()) is removed: no test proves that the import asks no pin question for a game that exists. |
| R-31 | 9 | 10 | blocker | in-change | unmet-requirement | ["artifact",["review","requirement"],"The import changes no world that exists"] | resolved | resolved in round 10 from fixed 58241732a426780ca70eed7d8e40040744088713 | 9 |  |  | the requirement 'The import changes no world that exists' is PARTIAL: The code holds: pins() at crates/mu-cli/src/world_import.rs:233 asks only for a new game. The scenario 'A game that exists with its own settings' says the import 'asks no pin question', and its only test uses a game with no TLS and asserts nothing on stderr, so it passes with that check removed (ver-1). |
| R-32 | 11 | 12 | should-fix | in-change | false-test | ["path","crates/mu-cli/tests/world_import.rs",432] | resolved | resolved in round 12 from fixed 557bde7914ec2871ba4d9a943dfb21d93ec0d9bb | 11 |  |  | The only binary test of 'The user says yes' asserts the host and a colon, not the port, so a pin question with a wrong or missing port still passes. |
| R-33 | 11 | 12 | blocker | in-change | unmet-requirement | ["artifact",["review","requirement"],"The import asks before it pins a certificate"] | resolved | resolved in round 12 from fixed 557bde7914ec2871ba4d9a943dfb21d93ec0d9bb | 11 |  |  | the requirement 'The import asks before it pins a certificate' is PARTIAL: The code holds for each scenario. The scenario 'The user says yes' wants stderr to show the host and port, and its only test asserts '127.0.0.1:' with no port, so a question with a wrong port passes (ver-1). |
| R-34 | 12 | 12 | should-fix | in-change | unmet-requirement | ["artifact",["review","not-run"],"A certificate that no pin can accept"] |  |  |  |  |  | covered row 'A certificate that no pin can accept' has no verification run |

## Reviewed files

| path | content |
|---|---|
| .changes/unreleased/Added-20261214-074652.794.yaml | 9b4f9bb58b4df9e5b589c640f87bdc985a906311 |
| architecture/model.c4 | 74b8d047b9fc41b49e538c00d80a1c45e878ad97 |
| crates/mu-cli/src/lib.rs | 5d63fb0b9827069f9c320784bed52d267530d382 |
| crates/mu-cli/src/password.rs | 928e24cc6be71a19c0186257428e049154e16fcd |
| crates/mu-cli/src/world.rs | f80dce0465185209c8596456fffdb5574f3bbc44 |
| crates/mu-cli/src/world_import.rs | 7aed44627b2d3bde0c91cbd1b65d66a16c97113a |
| crates/mu-cli/tests/world_import.rs | 42db972aa9b0bd9962a7e9fece17a49a622f7ab2 |
| crates/mu-core/src/import/beipmu.rs | fabb87aae7027829ad84866dad882751fcd4954b |
| crates/mu-core/src/import/beipmu/tests.rs | f159cd551acb05038d749eb05425ba3894d5dda0 |
| crates/mu-core/src/import/beipmu/tree.rs | 6aa68497505ac08d6c9111488403cc2d46081df8 |
| crates/mu-core/src/import/mod.rs | 4f2559a269e5edc3cefcd342f771462de777d0b0 |
| crates/mu-core/src/lib.rs | e3fea8618380d35c51f47d4d77dbc93f2ecde7c7 |
| crates/mu-core/src/tls.rs | ba66a55ea9a5ddfd989f6a4e76e50815cb51f585 |
| crates/mu-core/src/world/mod.rs | 55632a21256e86d9c42c2117a22e53aab2399969 |
| crates/mu-core/src/world/new_files.rs | 60ae4ab1d8cbe298256cafe9a05abd2249ee287b |
| crates/mu-core/tests/tls.rs | c0aa6dc5fde90595387ad67af403c8e6e03387a7 |
| crates/mu-core/tests/world_config.rs | 01f8d7754a8026433e7a44f7ad9861b558abcfda |
| crates/mu-proto/proto/mu/v1/portal.proto | 44ac8bdc8a486cff988fb5274631993a8a891308 |
| crates/mu-server/src/service.rs | b989022285b5d0868651a6bd341e0dfd155575ae |
| crates/mu-server/src/store/worlds.rs | be52fa7e25e217dcf7da3b87772c088faef25976 |
| crates/mu-server/tests/store.rs | 79ac45f3c482efcf79c302155fdbaa5a2add4b92 |
| docs/src/content/docs/decisions/importers.md | e806abf465baaf667f428e737dd47a5ccb230a8c |
| docs/src/content/docs/decisions/tls.md | 2bab6eb490bec0c4c3c997bddfe397259d0d5d65 |
| docs/src/content/docs/guides/configuration.md | 0cacba4549c9bfabce334d6045d80aaa9e8aa485 |
| docs/src/content/docs/guides/secrets.md | 8177dab13371ec54be609eb3665eb228fbd07258 |
| openspec/changes/beipmu-import/.openspec.yaml | be72342b2344df7e7c1b3e878264ce2240e7abcd |
| openspec/changes/beipmu-import/clarify.md | e9b685def9f8af43f3e22256b0b51f1ed8320ba7 |
| openspec/changes/beipmu-import/design.md | 183148ef387e29e6879977fe63cf326cfa297e6a |
| openspec/changes/beipmu-import/proposal.md | 2da28fc573edabbde057f76b0695bb0dc2993d7b |
| openspec/changes/beipmu-import/specs/world-import/spec.md | 319b7b9477551ea51da5183220dfb30784baa3b5 |
| openspec/changes/beipmu-import/tasks.md | sha256:dcec83a99155339747f1827935e7f54b8ca8a5e541e3d0887435cb73b52ab1bc |
| openspec/review.json | absent |

## Plan review (2026-12-14)

Verdict approve at head f2b5714c477149db9929d6724743d26c9d261e5b.

### Findings

| id | lens | severity | scope | claim | evidence | action | mark | judge | consequence |
|---|---|---|---|---|---|---|---|---|---|

### Coverage matrix

| scenario | covered by | status | verified | added |
|---|---|---|---|---|

### Not run

Plan phase: no verification runs.
