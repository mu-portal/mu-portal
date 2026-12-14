---
verdict: changes-requested
phase: implementation
reviewed_at: 2026-12-14T16:36:19+00:00
head: b0dc69ffae7729cf94032f8f75b40502ede9440c
round: 6
next_id: 32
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
| R-31 | verify | blocker | in-change | the requirement 'The login comes from the connect string' is PARTIAL: The code holds for the sentence and each scenario. The scenario 'A connect string that the import cannot read' has no test that fails when its message is wrong: each_no_login_names_its_reason asserts only the enum NoLoginReason::Unreadable, and no test asserts the text of that reason, so a wrong Display arm for Unreadable passes (ver-1). | review > requirement — "The login comes from the connect string" | change the code or the test so that the requirement is met, or change the delta spec |  |  | unmet-requirement |
| R-29 | verify | should-fix | in-change | The scenario 'A connect string that the import cannot read' says that stderr says the import cannot read the connect string. The only test of that case asserts the enum NoLoginReason::Unreadable, and no test asserts the text of its Display arm. A build whose Unreadable arm prints another reason, such as 'the connect string is empty', passes every test. | crates/mu-core/src/import/beipmu/tests.rs:300 — "NoLoginReason::Unreadable," | Assert the note text for the Unreadable case, for example that the note of each_no_login_names_its_reason ends with 'logs in by hand: the connect string is not text that the import can read', or add a character with an unclosed Connect quote to no_output_and_no_file_holds_a_password and assert its stderr line. |  |  | false-test |
| R-30 | verify | should-fix | in-change | I1 and task 2.1 name no_output_and_no_file_holds_a_password as the test with one world for each reason, and its comment says its characters give each reason. It has no world for NoLoginReason::Unreadable, NoLoginReason::NoName or AntiIdleReason::Unreadable, so I1 is not checked at the binary for those three reasons. | crates/mu-cli/tests/world_import.rs:120 — "// One character with a login, and characters that between them give each reason of no login" | Add to the characters of no_output_and_no_file_holds_a_password one with an unclosed quoted Connect that holds the password, one with an empty name, and one with an unclosed quoted IdleString that holds the password, and assert the stderr line of each reason. The first also closes ver-1. |  |  | false-test |

## Repeats

None.

## Accepted

None.

## Rounds

| round | phase | kind | head | digest | specs | verdict | new | repeats | regressions | resolved | decision |
|---|---|---|---|---|---|---|---|---|---|---|---|
| 1 | plan | pass | 378bf9ceddf21e9b2dcddd7283e455d2992a722e | 694b0c48a7cdd28931bed7c4359f91251b064926522b4f018f2b4f6c0efe46ca | 8ac7ede9f16f | changes-requested | 13 | 0 | 0 | 0 |  |
| 2 | plan | check | 1ef1ed694f5bc9a3ac21631d026710a6b842c8d5 | ebb85999424a34cf97b035b25dade5fb0995184fb25f34db94ebe48d8ae29015 | 4e4d6e4069d1 | changes-requested | 1 | 0 | 0 | 0 |  |
| 3 | plan | check | 41aa1323c76ce737c8681e0c70239657f23f6cf4 | 35547786b164ce8e1a4662856456ecf5dfa340733ca07eb821b729bedf8f82ac | 4e4d6e4069d1 | approve | 0 | 0 | 0 | 1 |  |
| 4 | implementation | pass | 815f7aa3aeb32563169d23df9ae7ca123fa006ee | 6a36e624083524656a2a051b40a259a710d50101b6c56d06ae5e843d20406400 | 4e4d6e4069d1 | changes-requested | 14 | 0 | 0 | 13 |  |
| 5 | implementation | retry | 5fb6cbd555680238152b4edb5038160b8a40d3df | dc560aaa7b9d91286daaa814ed24274519855ad8b274bf940c2d011dc579aaaa | 4e4d6e4069d1 | approve | 0 | 0 | 0 | 5 |  |
| 6 | implementation | pass | b0dc69ffae7729cf94032f8f75b40502ede9440c | 160c29f52042037fb97ab8e7c6ec4bc539229bdc4e8c7578a475ea3c04bac8e9 | 7045e1b3b068 | changes-requested | 3 | 0 | 0 | 0 |  |

## Judge

judge: 4 questions, 0.000 USD

## Requirements

| requirement | grade | evidence | reason | round |
|---|---|---|---|---|
| A filter chooses the worlds by their id | MET | crates/mu-core/src/import/mod.rs:137 — "included && !excluded"; crates/mu-core/src/rules.rs:95 — ".case_insensitive(folded)"; crates/mu-core/src/import/beipmu.rs:228 — "let filtered = filter.retain(&mut self.worlds, \|world\| world.id.to_string());"; crates/mu-cli/src/world_import.rs:75 — "let filter = match Filter::new(&args.include, &args.exclude) {"; crates/mu-cli/tests/world_import.rs:577 — "assert_eq!(warned(&output, "left out by the filter: 2 worlds"), 1);"; crates/mu-core/src/import/beipmu/tests.rs:624 — "assert_eq!(ids(&plan), ["alpha-mush-2/aria"]);" |  | 6 |
| A match that fails takes no world | MET | crates/mu-core/src/import/mod.rs:129 — "*side == Side::Exclude"; crates/mu-cli/src/world_import.rs:142 — ""--{side} {pattern:?}: a match failed ({error}), so it counts as {counts}""; crates/mu-core/src/import/beipmu/tests.rs:695 — "assert_eq!(ids(&plan), [format!("{long}/aria")]);"; crates/mu-cli/tests/world_import.rs:695 — "assert!(!errors.contains("matches no world"), "{errors}");" |  | 6 |
| The import makes one world for each character | MET | crates/mu-core/src/import/beipmu.rs:367 — "let character_part = part(character_name, "character", "c-", &mut taken);"; crates/mu-core/src/import/beipmu/tests.rs:571 — "assert_eq!(ids(&plan), ["alpha-mush/aria", "alpha-mush/aria-2"]);"; crates/mu-cli/tests/world_import.rs:230 — ""alpha-mush-2/aria"," |  | 6 |
| The login comes from the connect string | PARTIAL | crates/mu-core/src/import/beipmu.rs:437 — "let reason = if unreadable {"; crates/mu-core/src/import/beipmu.rs:167 — "Self::Unreadable => "the connect string is not text that the import can read","; crates/mu-cli/tests/world_import.rs:149 — ""alpha-mush/bryn: logs in by hand: the character has no stored password","; crates/mu-core/src/import/beipmu/tests.rs:300 — "NoLoginReason::Unreadable," | The code holds for the sentence and each scenario. The scenario 'A connect string that the import cannot read' has no test that fails when its message is wrong: each_no_login_names_its_reason asserts only the enum NoLoginReason::Unreadable, and no test asserts the text of that reason, so a wrong Display arm for Unreadable passes (ver-1). | 6 |
| The import takes the connection settings | MET | crates/mu-core/src/import/beipmu.rs:490 — "let reason = if unreadable {"; crates/mu-core/src/import/beipmu.rs:266 — "write!(f, "{world}: the anti-idle line is not imported: {reason}")"; crates/mu-cli/tests/world_import.rs:154 — ""alpha-mush/erin: the anti-idle line is not imported: it is empty","; crates/mu-cli/tests/world_import.rs:155 — ""alpha-mush/finn: the anti-idle line is not imported: its time is no number or over 1440","; crates/mu-core/src/import/beipmu/tests.rs:258 — "assert_eq!(no_anti_idle(&plan), Some(reason), "{fields}");" |  | 6 |
| A dry run writes nothing | MET | crates/mu-cli/src/world_import.rs:160 — ""{}: {}{}, {}, {}","; crates/mu-cli/src/world_import.rs:97 — "if args.dry_run {"; crates/mu-cli/tests/world_import.rs:423 — ""alpha-mush/aria: mux.example.org:4201, iso-8859-1, login\\n""; crates/mu-cli/tests/world_import.rs:426 — "assert!(!socket.exists());" |  | 6 |

## Coverage matrix

| scenario | covered by | status | verified | added |
|---|---|---|---|---|
| Exclude | crates/mu-cli/tests/world_import.rs: an_excluded_world_is_not_added | covered | pass | 6 |
| Include and exclude | crates/mu-cli/tests/world_import.rs: include_and_exclude_choose_the_worlds; crates/mu-core/src/import/beipmu/tests.rs: the_filter_with_include_and_exclude | covered | pass | 6 |
| The case of a pattern | crates/mu-core/src/import/beipmu/tests.rs: the_filter_ignores_case | covered | pass | 6 |
| The ids stay | crates/mu-core/src/import/beipmu/tests.rs: the_filter_changes_no_id | covered | pass | 6 |
| A world that is left out | crates/mu-cli/tests/world_import.rs: a_world_that_is_left_out_is_not_named | covered | pass | 6 |
| A bad pattern | crates/mu-cli/tests/world_import.rs: a_bad_pattern_stops_before_the_file | covered | pass | 6 |
| A pattern that matches no world | crates/mu-cli/tests/world_import.rs: a_pattern_that_matches_nothing_warns | covered | pass | 6 |
| Every world left out | crates/mu-cli/tests/world_import.rs: a_filter_that_leaves_out_every_world_reaches_no_server | covered | pass | 6 |
| A dry run | crates/mu-cli/tests/world_import.rs: a_dry_run_shows_only_the_filtered_worlds | covered | pass | 6 |
| A match that fails | crates/mu-cli/tests/world_import.rs: a_failed_match_warns_once; crates/mu-core/src/import/beipmu/tests.rs: a_match_past_the_limit_leaves_the_world_out | covered | pass | 6 |
| A failed include | crates/mu-core/src/import/beipmu/tests.rs: a_match_past_the_limit_leaves_the_world_out | covered | pass | 6 |
| The base file | crates/mu-cli/tests/world_import.rs: no_output_and_no_file_holds_a_password; crates/mu-core/src/import/beipmu/tests.rs: the_settings_of_a_server_and_a_character | covered | pass | 6 |
| Two characters of one server | crates/mu-cli/tests/world_import.rs: each_setting_of_a_server_and_a_character; crates/mu-core/src/import/beipmu/tests.rs: the_settings_of_a_server_and_a_character | covered | pass | 6 |
| Another type | crates/mu-cli/tests/world_import.rs: each_setting_of_a_server_and_a_character | covered | pass | 6 |
| Names that are no ids | crates/mu-cli/tests/world_import.rs: each_setting_of_a_server_and_a_character | covered | pass | 6 |
| A long name and a name with no letter | crates/mu-core/src/import/beipmu/tests.rs: ids_at_the_limits | covered | pass | 6 |
| A server with no character | crates/mu-cli/tests/world_import.rs: each_setting_of_a_server_and_a_character | covered | pass | 6 |
| A host that the import cannot use | crates/mu-cli/tests/world_import.rs: each_setting_of_a_server_and_a_character; crates/mu-core/src/import/beipmu/tests.rs: the_host_and_port_at_the_limits | covered | pass | 6 |
| Equal names of one server | crates/mu-core/src/import/beipmu/tests.rs: equal_names_of_one_server | covered | pass | 6 |
| A template with placeholders | crates/mu-cli/tests/world_import.rs: no_output_and_no_file_holds_a_password | covered | pass | 6 |
| A password in the connect string | crates/mu-core/src/import/beipmu/tests.rs: a_login_of_three_words_gives_its_password | covered | pass | 6 |
| A name with a space | crates/mu-cli/tests/world_import.rs: each_setting_of_a_server_and_a_character | covered | pass | 6 |
| A delayed login | crates/mu-core/src/import/beipmu/tests.rs: a_delay_around_the_login_is_noted; crates/mu-cli/tests/world_import.rs: each_setting_of_a_server_and_a_character | covered | pass | 6 |
| More lines than the login | crates/mu-cli/tests/world_import.rs: each_setting_of_a_server_and_a_character | covered | pass | 6 |
| A login with no password | crates/mu-cli/tests/world_import.rs: each_setting_of_a_server_and_a_character | covered | pass | 6 |
| A guest login | crates/mu-core/src/import/beipmu/tests.rs: a_name_equal_to_the_password_keeps_the_login | covered | pass | 6 |
| A password that the line holds twice | crates/mu-core/src/import/beipmu/tests.rs: the_password_guard_edges | covered | pass | 6 |
| A connect string that the import does not know | crates/mu-cli/tests/world_import.rs: no_output_and_no_file_holds_a_password; each_setting_of_a_server_and_a_character | covered | pass | 6 |
| A placeholder with no password | crates/mu-cli/tests/world_import.rs: no_output_and_no_file_holds_a_password | covered | pass | 6 |
| No connect string | crates/mu-cli/tests/world_import.rs: no_output_and_no_file_holds_a_password | covered | pass | 6 |
| A connect string that the import cannot read | crates/mu-core/src/import/beipmu/tests.rs: each_no_login_names_its_reason | partial | pass | 6 |
| TLS | crates/mu-cli/tests/world_import.rs: a_yes_pins_the_certificate_and_the_world_connects | covered | pass | 6 |
| The character set | crates/mu-cli/tests/world_import.rs: each_setting_of_a_server_and_a_character | covered | pass | 6 |
| A character set that mu cannot use | crates/mu-cli/tests/world_import.rs: each_setting_of_a_server_and_a_character | covered | pass | 6 |
| The anti-idle line | crates/mu-cli/tests/world_import.rs: each_setting_of_a_server_and_a_character | covered | pass | 6 |
| An anti-idle line that mu cannot use | crates/mu-cli/tests/world_import.rs: no_output_and_no_file_holds_a_password; crates/mu-core/src/import/beipmu/tests.rs: each_anti_idle_note_names_its_reason | covered | pass | 6 |
| The limits of the anti-idle time | crates/mu-core/src/import/beipmu/tests.rs: the_anti_idle_minutes_at_the_limits; crates/mu-cli/tests/world_import.rs: no_output_and_no_file_holds_a_password | covered | pass | 6 |
| Connect at start | crates/mu-cli/tests/world_import.rs: each_setting_of_a_server_and_a_character | covered | pass | 6 |
| The plan of the base file | crates/mu-cli/tests/world_import.rs: a_dry_run_reaches_no_server_and_writes_nothing | covered | pass | 6 |

### Not run

None.

## Verification runs

- exit 0: `cargo nextest run -p mu-core --locked -E 'test(filter) | test(retain) | test(pattern) | test(limit)'`
- exit 0: `cargo nextest run -p mu-core --locked -E 'test(beipmu)'`
- exit 0: `cargo nextest run -p mu-core --locked -E 'test(equal_names_of_one_server)'`
- exit 0: `cargo nextest run -p mu-cli --locked -E 'binary(world_import) | test(world_import)'`
- exit 0: `mise run lint:changes`
- exit 0: `cargo nextest run -p mu-cli --locked -E 'test(=a_bad_pattern_stops_before_the_file) | test(=a_dry_run_reaches_no_server_and_writes_nothing) | test(=a_dry_run_shows_only_the_filtered_worlds) | test(=a_failed_match_warns_once) | test(=a_filter_that_leaves_out_every_world_reaches_no_server) | test(=a_pattern_that_matches_nothing_warns) | test(=a_world_that_is_left_out_is_not_named) | test(=a_yes_pins_the_certificate_and_the_world_connects) | test(=an_excluded_world_is_not_added) | test(=each_setting_of_a_server_and_a_character) | test(=include_and_exclude_choose_the_worlds) | test(=no_output_and_no_file_holds_a_password)'`
- exit 0: `cargo nextest run -p mu-core --locked -E 'test(a_delay_around_the_login_is_noted) | test(a_login_of_three_words_gives_its_password) | test(a_match_past_the_limit_leaves_the_world_out) | test(a_name_equal_to_the_password_keeps_the_login) | test(each_anti_idle_note_names_its_reason) | test(each_no_login_names_its_reason) | test(equal_names_of_one_server) | test(ids_at_the_limits) | test(the_anti_idle_minutes_at_the_limits) | test(the_filter_changes_no_id) | test(the_filter_ignores_case) | test(the_filter_with_include_and_exclude) | test(the_host_and_port_at_the_limits) | test(the_password_guard_edges) | test(the_settings_of_a_server_and_a_character)'`

## Dropped

None.

## Lens notes

- verify: All 6 tasks are done in apply.json, and the 5 verification runs passed.
- verify: The fix of R-15 holds: a failed include now gives no hit, so another include can take the world (crates/mu-core/src/import/mod.rs:127-130), and a_match_past_the_limit_leaves_the_world_out asserts it.
- verify: The fix of R-16 holds: no_output_and_no_file_holds_a_password now asserts the texts 'it is empty' (Erin) and 'its time is no number or over 1440' (Finn).
- verify: The fix of R-17 holds: D1 now names Filter::retain(items, id), as the code has it.
- verify: D1 to D5 match the code: the shared build() of rules.rs, the check orders of D4, the count line in singular and plural, and the preview line of D5.
- verify: Waits: the new binary tests wait only through ServerBuilder::start, which waits for the serving line of the server, and logs_in, which waits for the login line at the game. Each proves the state of the component that the next step needs.

## Ledger

| id | first | last | severity | scope | consequence | location | disposition | basis | fixed_after | override | judge | claim |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| R-1 | 1 | 4 | blocker | in-change | unmet-requirement | ["artifact",[".openspec.yaml","goal"],"say how the import handles names that give the same id"] | resolved | resolved in round 4 from fixed 87133993066700387d5fc808a24a54468d3bedef | 1 |  | severity? should-fix 0.80 | The ask to say how names that give the same id are handled, and the What Changes item for the configuration guide, are carried by no requirement of the delta spec. Only task 3.1 does this work, and no requirement or scenario says what the guide must state. |
| R-2 | 1 | 4 | blocker | in-change | unmet-requirement | ["artifact",["specs/world-import/spec.md","Scenario: Include and exclude"],"and the user gives `--include ^alpha --include /bryn$ --exclude beta/`"] | resolved | resolved in round 4 from fixed 87133993066700387d5fc808a24a54468d3bedef | 1 |  | severity? should-fix 0.77 | pap-2: The THEN of the scenario cannot hold under the requirement. `Beta MUSH` gives the game id `beta-mush`, so `--exclude beta/` matches no id, and `beta-mush/bryn` still matches `--include /bryn$`. The import would add `beta-mush/bryn` and warn that `beta/` matches no world.; ped-1: The exclude pattern beta/ matches no planned id, since the game part is beta-mush, so beta-mush/bryn passes /bryn$ and the THEN cannot hold for a correct filter. |
| R-3 | 1 | 4 | should-fix | in-change | false-test | ["artifact",["specs/world-import/spec.md","Scenario: A world that is left out"],"stderr names neither world, and no certificate check reaches their game"] | resolved | resolved in round 4 from fixed 87133993066700387d5fc808a24a54468d3bedef | 1 |  |  | The THEN checks only stderr, but the exists line of a world goes to stdout, so a build that prints `exists, not changed` for a left-out world passes. |
| R-4 | 1 | 4 | should-fix | in-change | unmet-requirement | ["artifact",["tasks.md","2. The command"],"`a_world_that_is_left_out_is_not_named`, `a_bad_pattern_stops_before_the_file`"] | resolved | resolved in round 4 from fixed 87133993066700387d5fc808a24a54468d3bedef | 1 |  |  | Task 2.1 names a_world_that_is_left_out_is_not_named but no step that proves no certificate check reaches the game of a left-out world. |
| R-5 | 1 | 4 | should-fix | in-change | false-test | ["artifact",["design.md","D3: The filter runs on the plan, after the ids"],"then prints `left out by the filter: <n> worlds` when n is over 0"] | resolved | resolved in round 4 from fixed 87133993066700387d5fc808a24a54468d3bedef | 1 |  |  | D3 prints `<n> worlds` for every n, so n=1 gives `1 worlds`; the scenarios test only n=1 and a substring `1 world` passes on the plural. |
| R-6 | 1 | 4 | should-fix | in-change | wrong-behaviour | ["artifact",["design.md","D2: The patterns use the regex rules of the rules, with no regard to case"],"A match that fails at run time, such as one past the backtrack limit, leaves the world out, and the warning names the pattern."] | resolved | resolved in round 4 from fixed 87133993066700387d5fc808a24a54468d3bedef | 1 |  |  | D2 leaves a world out when a match fails at run time, and no task tests a match past the backtrack limit, so a build that keeps the world passes. |
| R-7 | 1 | 4 | should-fix | in-change | false-test | ["artifact",["specs/world-import/spec.md","Scenario: A bad pattern"],"the command fails before it reads the file, and stderr names `--exclude`"] | resolved | resolved in round 4 from fixed 87133993066700387d5fc808a24a54468d3bedef | 1 |  |  | The THEN says the command fails before it reads the file; a test with a readable file also passes when the file is read first. |
| R-8 | 1 | 4 | should-fix | in-change | false-test | ["artifact",["design.md","D3: The filter runs on the plan, after the ids"],"A pattern that does not compile fails the command with the flag and the error of the regex, and with no text of the file."] | resolved | resolved in round 4 from fixed 87133993066700387d5fc808a24a54468d3bedef | 1 |  |  | Only a bad --exclude is tested, so a build that names --exclude for a bad --include pattern passes. |
| R-9 | 1 | 4 | should-fix | in-change | wrong-behaviour | ["artifact",["design.md","D4: Each note of no login and no anti-idle line carries its reason"],"The checks run in the order of the table, and the first that fails gives the reason."] | resolved | resolved in round 4 from fixed 87133993066700387d5fc808a24a54468d3bedef | 1 |  |  | D4 makes the first failing check give the reason, but each planned reason test has one failing check, so any order passes. |
| R-10 | 1 | 4 | should-fix | in-change | wrong-behaviour | ["artifact",["design.md","D4: Each note of no login and no anti-idle line carries its reason"],"\| no anti-idle \| `IdleString` is empty \| `it is empty` \|"] | resolved | resolved in round 4 from fixed 87133993066700387d5fc808a24a54468d3bedef | 1 |  |  | The D4 table names an empty IdleString but not an absent one, which an existing test already exercises, and no planned test fixes its reason. |
| R-11 | 1 | 4 | suggestion | in-change |  | ["artifact",["design.md","Risks / Trade-offs"],"The proposal states it, and a later import of rules will take the same filter."] | resolved | resolved in round 4 from fixed 87133993066700387d5fc808a24a54468d3bedef | 1 |  | scope? deviates-design 0.60; severity? should-fix 0.80 | The mitigation of the risk about the trigger counts points to the proposal and to a later import, and no task does anything for it. Task 3.1 does not say that the guide states that the counts and the server notes include worlds that the filter leaves out. |
| R-12 | 1 | 4 | suggestion | in-change |  | ["path","crates/mu-cli/src/world_import.rs",74] | resolved | resolved in round 4 from fixed 87133993066700387d5fc808a24a54468d3bedef | 1 |  | severity? should-fix 0.65 | A filter that leaves out every world is no scenario and not in Not covered; after retain the plan is empty, which would either warn that the file holds no world or reach the server with nothing to add. |
| R-13 | 1 | 4 | suggestion | in-change |  | ["artifact",["design.md","D2: The patterns use the regex rules of the rules, with no regard to case"],"`compile_folded`, that builds the pattern with the same backtrack limit and `case_insensitive(true)`"] | resolved | resolved in round 4 from fixed 87133993066700387d5fc808a24a54468d3bedef | 1 |  |  | compile_folded repeats the whole RegexBuilder block of compile and differs by one flag. |
| R-14 | 2 | 3 | blocker | in-change | unmet-requirement | ["artifact",["review","spec-check"],"unmapped design.md \\"The import makes one world for each character\\" the requirement has no line in ## Requirement map"] | resolved | resolved in round 3 from fixed 74ed03e74801010281e3ad079688a22b5357ad05 | 2 |  |  | spec_check.py: unmapped design.md "The import makes one world for each character" the requirement has no line in ## Requirement map |
| R-15 | 4 | 5 | blocker | in-change | unmet-requirement | ["path","crates/mu-core/src/import/mod.rs",127] | resolved | resolved in round 5 from fixed c5936aabf9c836386e7989c538e07fe00614167e | 4 |  | severity? should-fix 0.60 | Filter::takes leaves out a world whenever any pattern fails at run time, also a failed include pattern when another include pattern already matched and no exclude pattern matched or failed. Such a world is decided by the rule, and the requirement says to take it. Input: a server named with 60 `a`, the character Aria, and `--include aria --include '^(a\|aa)+\\1b'`: `aria` matches, the second include passes the backtrack limit (as a_match_past_the_limit_leaves_the_world_out shows on the same id shape), and the world is left out. |
| R-16 | 4 | 5 | should-fix | in-change | false-test | ["path","crates/mu-core/src/import/beipmu/tests.rs",257] | resolved | resolved in round 5 from fixed c5936aabf9c836386e7989c538e07fe00614167e | 4 |  |  | The scenarios name the stderr message of an empty anti-idle line and of a time out of range, but the only tests of those two reasons assert the AntiIdleReason enum. No test asserts the texts `it is empty` and `its time is no number or over 1440 minutes`, so a wrong Display arm for Empty or Time passes. no_output_and_no_file_holds_a_password, which I1 and task 2.1 name as the test with one world of each reason, has no world for these two reasons. |
| R-17 | 4 | 5 | should-fix | in-change | drift | ["artifact",["design.md","D1: The filter is a type of the import module of mu-core"],"compiles each pattern, and `Filter::keeps(id)`"] | resolved | resolved in round 5 from fixed c5936aabf9c836386e7989c538e07fe00614167e | 4 |  |  | D1 names `Filter::keeps(id)` as the call that answers for one id. The code has no keeps: the public API is the generic Filter::retain over a list, with a private takes that also needs the match and failure flags. design.md records no deviation. |
| R-18 | 4 | 4 | should-fix | in-change | unmet-requirement | ["artifact",["review","not-run"],"The base file"] | refuted | The covering tests exist and pass at head; the controller ran them for round 5, so verification-runs.txt of that round names each one |  |  |  | covered row 'The base file' has no verification run |
| R-19 | 4 | 4 | should-fix | in-change | unmet-requirement | ["artifact",["review","not-run"],"Two characters of one server"] | refuted | The covering tests exist and pass at head; the controller ran them for round 5, so verification-runs.txt of that round names each one |  |  |  | covered row 'Two characters of one server' has no verification run |
| R-20 | 4 | 4 | should-fix | in-change | unmet-requirement | ["artifact",["review","not-run"],"A long name and a name with no letter"] | refuted | The covering tests exist and pass at head; the controller ran them for round 5, so verification-runs.txt of that round names each one |  |  |  | covered row 'A long name and a name with no letter' has no verification run |
| R-21 | 4 | 4 | should-fix | in-change | unmet-requirement | ["artifact",["review","not-run"],"A host that the import cannot use"] | refuted | The covering tests exist and pass at head; the controller ran them for round 5, so verification-runs.txt of that round names each one |  |  |  | covered row 'A host that the import cannot use' has no verification run |
| R-22 | 4 | 4 | should-fix | in-change | unmet-requirement | ["artifact",["review","not-run"],"A password in the connect string"] | refuted | The covering tests exist and pass at head; the controller ran them for round 5, so verification-runs.txt of that round names each one |  |  |  | covered row 'A password in the connect string' has no verification run |
| R-23 | 4 | 4 | should-fix | in-change | unmet-requirement | ["artifact",["review","not-run"],"A delayed login"] | refuted | The covering tests exist and pass at head; the controller ran them for round 5, so verification-runs.txt of that round names each one |  |  |  | covered row 'A delayed login' has no verification run |
| R-24 | 4 | 4 | should-fix | in-change | unmet-requirement | ["artifact",["review","not-run"],"A guest login"] | refuted | The covering tests exist and pass at head; the controller ran them for round 5, so verification-runs.txt of that round names each one |  |  |  | covered row 'A guest login' has no verification run |
| R-25 | 4 | 4 | should-fix | in-change | unmet-requirement | ["artifact",["review","not-run"],"A password that the line holds twice"] | refuted | The covering tests exist and pass at head; the controller ran them for round 5, so verification-runs.txt of that round names each one |  |  |  | covered row 'A password that the line holds twice' has no verification run |
| R-26 | 4 | 4 | should-fix | in-change | unmet-requirement | ["artifact",["review","not-run"],"TLS"] | refuted | The covering tests exist and pass at head; the controller ran them for round 5, so verification-runs.txt of that round names each one |  |  |  | covered row 'TLS' has no verification run |
| R-27 | 4 | 5 | blocker | in-change | unmet-requirement | ["artifact",["review","requirement"],"A filter chooses the worlds by their id"] | resolved | resolved in round 5 from fixed c5936aabf9c836386e7989c538e07fe00614167e | 4 |  |  | the requirement 'A filter chooses the worlds by their id' is PARTIAL: The sentence "the import SHALL take only each world whose id matches an include pattern ... and whose id matches no exclude pattern" fails for `--include aria --include '^(a\|aa)+\\1b'` on a world `<60 a>/aria`: `aria` matches and no exclude is given, but the second include fails at run time and takes sets the world out (ver-1). Every scenario holds and has a test that fails without it. |
| R-28 | 4 | 5 | blocker | in-change | unmet-requirement | ["artifact",["review","requirement"],"The import takes the connection settings"] | resolved | resolved in round 5 from fixed c5936aabf9c836386e7989c538e07fe00614167e | 4 |  |  | the requirement 'The import takes the connection settings' is PARTIAL: The code holds. Two scenario messages have no test that fails without them: for `An anti-idle line that mu cannot use` with an empty IdleString, and for `The limits of the anti-idle time` with 1441, only the enum is asserted, so a wrong text for AntiIdleReason::Empty or ::Time passes every test (ver-2). |
| R-29 | 6 | 6 | should-fix | in-change | false-test | ["path","crates/mu-core/src/import/beipmu/tests.rs",300] | fixed | 656e29d87352ae8647bb614888744d5c01f94c6f | 6 |  |  | The scenario 'A connect string that the import cannot read' says that stderr says the import cannot read the connect string. The only test of that case asserts the enum NoLoginReason::Unreadable, and no test asserts the text of its Display arm. A build whose Unreadable arm prints another reason, such as 'the connect string is empty', passes every test. |
| R-30 | 6 | 6 | should-fix | in-change | false-test | ["path","crates/mu-cli/tests/world_import.rs",120] | fixed | 656e29d87352ae8647bb614888744d5c01f94c6f | 6 |  |  | I1 and task 2.1 name no_output_and_no_file_holds_a_password as the test with one world for each reason, and its comment says its characters give each reason. It has no world for NoLoginReason::Unreadable, NoLoginReason::NoName or AntiIdleReason::Unreadable, so I1 is not checked at the binary for those three reasons. |
| R-31 | 6 | 6 | blocker | in-change | unmet-requirement | ["artifact",["review","requirement"],"The login comes from the connect string"] | fixed | 656e29d87352ae8647bb614888744d5c01f94c6f | 6 |  |  | the requirement 'The login comes from the connect string' is PARTIAL: The code holds for the sentence and each scenario. The scenario 'A connect string that the import cannot read' has no test that fails when its message is wrong: each_no_login_names_its_reason asserts only the enum NoLoginReason::Unreadable, and no test asserts the text of that reason, so a wrong Display arm for Unreadable passes (ver-1). |

## Reviewed files

| path | content |
|---|---|
| .changes/unreleased/Added-20261214-110911.718.yaml | f72278fdd0b6624bb09b22d883089caaa394ab83 |
| crates/mu-cli/src/world_import.rs | 973d84a6fad59a8c13dc6cccf8ab9c4d86497cc0 |
| crates/mu-cli/tests/world_import.rs | 8c2a85cf0d00e121ff37a03318f529025a0fcd06 |
| crates/mu-core/src/import/beipmu.rs | 3385aa7f9273cac8b9cd544231ec09329c1ff03a |
| crates/mu-core/src/import/beipmu/tests.rs | 0172253bebacb82652b913273047d18614756858 |
| crates/mu-core/src/import/mod.rs | 6796f769d055e6a44f8fed0f649136d6e23d1864 |
| crates/mu-core/src/rules.rs | baa45311f0716da5f7339652030b6e29a8d6339a |
| docs/src/content/docs/guides/configuration.md | 57bd54c7319930b6f7df6f2ce3b22c3d631ef8e7 |
| openspec/changes/beipmu-import-filter/.openspec.yaml | 004162079897230fab72af25bba6d7bb4f35579e |
| openspec/changes/beipmu-import-filter/clarify.md | 999d1320fc3100932844a321cc2e67df6c95cd29 |
| openspec/changes/beipmu-import-filter/design.md | 781a8273440257adbd48b42cda17e8e3cde2be8b |
| openspec/changes/beipmu-import-filter/proposal.md | c35515ce23cf6ff93a30b29562834094f3cb5d0f |
| openspec/changes/beipmu-import-filter/specs/world-import/spec.md | f975433d955ddd2b9a848292f13ce6b0f69b462c |
| openspec/changes/beipmu-import-filter/tasks.md | sha256:7cd14ec838f5094a14001a3dffb2f7129432231c07bcb434c3dd22e0f3839c45 |
| openspec/review.json | absent |

## Plan review (2026-12-14)

Verdict approve at head 41aa1323c76ce737c8681e0c70239657f23f6cf4.

### Findings

| id | lens | severity | scope | claim | evidence | action | mark | judge | consequence |
|---|---|---|---|---|---|---|---|---|---|

### Coverage matrix

| scenario | covered by | status | verified | added |
|---|---|---|---|---|

### Not run

Plan phase: no verification runs.
