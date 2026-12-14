---
verdict: changes-requested
phase: implementation
reviewed_at: 2026-12-14T16:16:20+00:00
head: 815f7aa3aeb32563169d23df9ae7ca123fa006ee
round: 4
next_id: 29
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
| R-15 | verify | blocker | in-change | Filter::takes leaves out a world whenever any pattern fails at run time, also a failed include pattern when another include pattern already matched and no exclude pattern matched or failed. Such a world is decided by the rule, and the requirement says to take it. Input: a server named with 60 `a`, the character Aria, and `--include aria --include '^(a\|aa)+\\1b'`: `aria` matches, the second include passes the backtrack limit (as a_match_past_the_limit_leaves_the_world_out shows on the same id shape), and the world is left out. | crates/mu-core/src/import/mod.rs:127 — "broken = true;" | In takes, let a failed exclude pattern leave the world out, and let a failed include pattern only fail to include, so the world stays when another include pattern matched (or say the run-time failure rule in the requirement sentence). Add a unit case with a matching include beside a failing include. |  | severity? should-fix 0.60 | unmet-requirement |
| R-27 | verify | blocker | in-change | the requirement 'A filter chooses the worlds by their id' is PARTIAL: The sentence "the import SHALL take only each world whose id matches an include pattern ... and whose id matches no exclude pattern" fails for `--include aria --include '^(a\|aa)+\\1b'` on a world `<60 a>/aria`: `aria` matches and no exclude is given, but the second include fails at run time and takes sets the world out (ver-1). Every scenario holds and has a test that fails without it. | review > requirement — "A filter chooses the worlds by their id" | change the code or the test so that the requirement is met, or change the delta spec |  |  | unmet-requirement |
| R-28 | verify | blocker | in-change | the requirement 'The import takes the connection settings' is PARTIAL: The code holds. Two scenario messages have no test that fails without them: for `An anti-idle line that mu cannot use` with an empty IdleString, and for `The limits of the anti-idle time` with 1441, only the enum is asserted, so a wrong text for AntiIdleReason::Empty or ::Time passes every test (ver-2). | review > requirement — "The import takes the connection settings" | change the code or the test so that the requirement is met, or change the delta spec |  |  | unmet-requirement |
| R-16 | verify | should-fix | in-change | The scenarios name the stderr message of an empty anti-idle line and of a time out of range, but the only tests of those two reasons assert the AntiIdleReason enum. No test asserts the texts `it is empty` and `its time is no number or over 1440 minutes`, so a wrong Display arm for Empty or Time passes. no_output_and_no_file_holds_a_password, which I1 and task 2.1 name as the test with one world of each reason, has no world for these two reasons. | crates/mu-core/src/import/beipmu/tests.rs:257 — "assert_eq!(no_anti_idle(&plan), Some(reason), "{fields}");" | Add to no_output_and_no_file_holds_a_password one character with IdleEnabled=true and an empty IdleString, and one with IdleTimeout=1441, and assert the stderr lines `<id>: the anti-idle line is not imported: it is empty` and `<id>: the anti-idle line is not imported: its time is no number or over 1440 minutes`. |  |  | false-test |
| R-17 | verify | should-fix | in-change | D1 names `Filter::keeps(id)` as the call that answers for one id. The code has no keeps: the public API is the generic Filter::retain over a list, with a private takes that also needs the match and failure flags. design.md records no deviation. | design.md > D1: The filter is a type of the import module of mu-core — "compiles each pattern, and `Filter::keeps(id)`" | Change D1 to name `Filter::retain(items, id)`, which keeps the items whose id the filter takes and reports the patterns, so the design states the API that the TinyFugue importer will use. |  |  | drift |
| R-18 | verify | should-fix | in-change | covered row 'The base file' has no verification run | review > not-run — "The base file" | run the covering test and record it in verification-runs.txt |  |  | unmet-requirement |
| R-19 | verify | should-fix | in-change | covered row 'Two characters of one server' has no verification run | review > not-run — "Two characters of one server" | run the covering test and record it in verification-runs.txt |  |  | unmet-requirement |
| R-20 | verify | should-fix | in-change | covered row 'A long name and a name with no letter' has no verification run | review > not-run — "A long name and a name with no letter" | run the covering test and record it in verification-runs.txt |  |  | unmet-requirement |
| R-21 | verify | should-fix | in-change | covered row 'A host that the import cannot use' has no verification run | review > not-run — "A host that the import cannot use" | run the covering test and record it in verification-runs.txt |  |  | unmet-requirement |
| R-22 | verify | should-fix | in-change | covered row 'A password in the connect string' has no verification run | review > not-run — "A password in the connect string" | run the covering test and record it in verification-runs.txt |  |  | unmet-requirement |
| R-23 | verify | should-fix | in-change | covered row 'A delayed login' has no verification run | review > not-run — "A delayed login" | run the covering test and record it in verification-runs.txt |  |  | unmet-requirement |
| R-24 | verify | should-fix | in-change | covered row 'A guest login' has no verification run | review > not-run — "A guest login" | run the covering test and record it in verification-runs.txt |  |  | unmet-requirement |
| R-25 | verify | should-fix | in-change | covered row 'A password that the line holds twice' has no verification run | review > not-run — "A password that the line holds twice" | run the covering test and record it in verification-runs.txt |  |  | unmet-requirement |
| R-26 | verify | should-fix | in-change | covered row 'TLS' has no verification run | review > not-run — "TLS" | run the covering test and record it in verification-runs.txt |  |  | unmet-requirement |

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

## Judge

judge: 6 questions, 0.000 USD

## Requirements

| requirement | grade | evidence | reason | round |
|---|---|---|---|---|
| A filter chooses the worlds by their id | PARTIAL | crates/mu-core/src/import/mod.rs:131 — "included && !excluded && !broken"; crates/mu-core/src/import/beipmu.rs:215 — "let filtered = filter.retain(&mut self.worlds, \|world\| world.id.to_string());"; crates/mu-cli/src/world_import.rs:88 — "let filtered = plan.retain(&filter);"; crates/mu-cli/tests/world_import.rs:541 — "assert_eq!(warned(&output, "left out by the filter: 1 world"), 1);"; crates/mu-core/src/import/beipmu/tests.rs:618 — "assert_eq!(ids(&plan), ["alpha-mush-2/aria"]);" | The sentence "the import SHALL take only each world whose id matches an include pattern ... and whose id matches no exclude pattern" fails for `--include aria --include '^(a\|aa)+\\1b'` on a world `<60 a>/aria`: `aria` matches and no exclude is given, but the second include fails at run time and takes sets the world out (ver-1). Every scenario holds and has a test that fails without it. | 4 |
| The import makes one world for each character | MET | crates/mu-core/src/import/beipmu.rs:354 — "let character_part = part(character_name, "character", "c-", &mut taken);"; crates/mu-core/src/import/beipmu.rs:552 — "while taken.contains(&candidate) {"; crates/mu-core/src/import/beipmu/tests.rs:565 — "assert_eq!(ids(&plan), ["alpha-mush/aria", "alpha-mush/aria-2"]);"; crates/mu-cli/tests/world_import.rs:225 — ""alpha-mush-2/aria"," |  | 4 |
| The login comes from the connect string | MET | crates/mu-core/src/import/beipmu.rs:421 — "let reason = if lines.is_empty() {"; crates/mu-core/src/import/beipmu.rs:423 — "} else if password.is_none() && lines.iter().any(\|line\| line.contains("%PASSWORD%")) {"; crates/mu-core/src/import/beipmu.rs:243 — "write!(f, "{world}: logs in by hand: {reason}")"; crates/mu-cli/tests/world_import.rs:146 — ""alpha-mush/bryn: logs in by hand: the character has no stored password","; crates/mu-cli/tests/world_import.rs:149 — ""alpha-mush/dana: logs in by hand: the connect string is empty","; crates/mu-core/src/import/beipmu/tests.rs:299 — "assert_eq!(no_login(&plan), Some(reason), "{fields}");" |  | 4 |
| The import takes the connection settings | PARTIAL | crates/mu-core/src/import/beipmu.rs:467 — "let reason = if line.is_empty() {"; crates/mu-core/src/import/beipmu.rs:253 — "write!(f, "{world}: the anti-idle line is not imported: {reason}")"; crates/mu-cli/tests/world_import.rs:150 — ""alpha-mush/dana: the anti-idle line is not imported: it has more than one line","; crates/mu-core/src/import/beipmu/tests.rs:257 — "assert_eq!(no_anti_idle(&plan), Some(reason), "{fields}");" | The code holds. Two scenario messages have no test that fails without them: for `An anti-idle line that mu cannot use` with an empty IdleString, and for `The limits of the anti-idle time` with 1441, only the enum is asserted, so a wrong text for AntiIdleReason::Empty or ::Time passes every test (ver-2). | 4 |
| A dry run writes nothing | MET | crates/mu-cli/src/world_import.rs:157 — ""{}: {}{}, {}, {}","; crates/mu-cli/src/world_import.rs:100 — "return crate::print_filtered("world", &preview(&plan.worlds));"; crates/mu-cli/tests/world_import.rs:418 — ""alpha-mush/aria: mux.example.org:4201, iso-8859-1, login\\n""; crates/mu-cli/tests/world_import.rs:421 — "assert!(!socket.exists());" |  | 4 |

## Coverage matrix

| scenario | covered by | status | verified | added |
|---|---|---|---|---|
| Exclude | crates/mu-cli/tests/world_import.rs: an_excluded_world_is_not_added | covered | pass | 4 |
| Include and exclude | crates/mu-cli/tests/world_import.rs: include_and_exclude_choose_the_worlds | covered | pass | 4 |
| The case of a pattern | crates/mu-core/src/import/beipmu/tests.rs: the_filter_ignores_case | covered | pass | 4 |
| The ids stay | crates/mu-core/src/import/beipmu/tests.rs: the_filter_changes_no_id | covered | pass | 4 |
| A world that is left out | crates/mu-cli/tests/world_import.rs: a_world_that_is_left_out_is_not_named | covered | pass | 4 |
| A bad pattern | crates/mu-cli/tests/world_import.rs: a_bad_pattern_stops_before_the_file | covered | pass | 4 |
| A pattern that matches no world | crates/mu-cli/tests/world_import.rs: a_pattern_that_matches_nothing_warns | covered | pass | 4 |
| Every world left out | crates/mu-cli/tests/world_import.rs: a_filter_that_leaves_out_every_world_reaches_no_server | covered | pass | 4 |
| A dry run | crates/mu-cli/tests/world_import.rs: a_dry_run_shows_only_the_filtered_worlds | covered | pass | 4 |
| The base file | crates/mu-cli/tests/world_import.rs: no_output_and_no_file_holds_a_password; crates/mu-core/src/import/beipmu/tests.rs: the_settings_of_a_server_and_a_character | covered | not-run | 4 |
| Two characters of one server | crates/mu-core/src/import/beipmu/tests.rs: the_settings_of_a_server_and_a_character | covered | not-run | 4 |
| Another type | crates/mu-cli/tests/world_import.rs: each_setting_of_a_server_and_a_character | covered | pass | 4 |
| Names that are no ids | crates/mu-cli/tests/world_import.rs: each_setting_of_a_server_and_a_character | covered | pass | 4 |
| A long name and a name with no letter | crates/mu-core/src/import/beipmu/tests.rs: ids_at_the_limits | covered | not-run | 4 |
| A server with no character | crates/mu-cli/tests/world_import.rs: each_setting_of_a_server_and_a_character | covered | pass | 4 |
| A host that the import cannot use | crates/mu-cli/tests/world_import.rs: each_setting_of_a_server_and_a_character; crates/mu-core/src/import/beipmu/tests.rs: the_host_and_port_at_the_limits | covered | not-run | 4 |
| Equal names of one server | crates/mu-core/src/import/beipmu/tests.rs: equal_names_of_one_server | covered | pass | 4 |
| A template with placeholders | crates/mu-cli/tests/world_import.rs: no_output_and_no_file_holds_a_password | covered | pass | 4 |
| A password in the connect string | crates/mu-core/src/import/beipmu/tests.rs: a_login_of_three_words_gives_its_password | covered | not-run | 4 |
| A name with a space | crates/mu-cli/tests/world_import.rs: each_setting_of_a_server_and_a_character | covered | pass | 4 |
| A delayed login | crates/mu-cli/tests/world_import.rs: each_setting_of_a_server_and_a_character; crates/mu-core/src/import/beipmu/tests.rs: a_delay_around_the_login_is_noted | covered | not-run | 4 |
| More lines than the login | crates/mu-cli/tests/world_import.rs: each_setting_of_a_server_and_a_character | covered | pass | 4 |
| A login with no password | crates/mu-cli/tests/world_import.rs: each_setting_of_a_server_and_a_character | covered | pass | 4 |
| A guest login | crates/mu-core/src/import/beipmu/tests.rs: a_name_equal_to_the_password_keeps_the_login | covered | not-run | 4 |
| A password that the line holds twice | crates/mu-core/src/import/beipmu/tests.rs: the_password_guard_edges; no_note_and_no_debug_text_holds_a_password | covered | not-run | 4 |
| A connect string that the import does not know | crates/mu-cli/tests/world_import.rs: no_output_and_no_file_holds_a_password; each_setting_of_a_server_and_a_character | covered | pass | 4 |
| A placeholder with no password | crates/mu-cli/tests/world_import.rs: no_output_and_no_file_holds_a_password | covered | pass | 4 |
| No connect string | crates/mu-cli/tests/world_import.rs: no_output_and_no_file_holds_a_password | covered | pass | 4 |
| TLS | crates/mu-core/src/import/beipmu/tests.rs: the_settings_of_a_server_and_a_character; crates/mu-cli/tests/world_import.rs: a_yes_pins_the_certificate_and_the_world_connects | covered | not-run | 4 |
| The character set | crates/mu-cli/tests/world_import.rs: each_setting_of_a_server_and_a_character | covered | pass | 4 |
| A character set that mu cannot use | crates/mu-cli/tests/world_import.rs: each_setting_of_a_server_and_a_character | covered | pass | 4 |
| The anti-idle line | crates/mu-cli/tests/world_import.rs: each_setting_of_a_server_and_a_character | covered | pass | 4 |
| An anti-idle line that mu cannot use | crates/mu-cli/tests/world_import.rs: no_output_and_no_file_holds_a_password; crates/mu-core/src/import/beipmu/tests.rs: each_anti_idle_note_names_its_reason | partial | pass | 4 |
| The limits of the anti-idle time | crates/mu-core/src/import/beipmu/tests.rs: the_anti_idle_minutes_at_the_limits | partial | pass | 4 |
| Connect at start | crates/mu-cli/tests/world_import.rs: each_setting_of_a_server_and_a_character | covered | pass | 4 |
| The plan of the base file | crates/mu-cli/tests/world_import.rs: a_dry_run_reaches_no_server_and_writes_nothing | covered | pass | 4 |

### Not run

- The base file: no verification run names the_settings_of_a_server_and_a_character
- Two characters of one server: no verification run names this row
- A long name and a name with no letter: no verification run names this row
- A host that the import cannot use: no verification run names the_host_and_port_at_the_limits
- A password in the connect string: no verification run names this row
- A delayed login: no verification run names a_delay_around_the_login_is_noted
- A guest login: no verification run names this row
- A password that the line holds twice: no verification run names the_password_guard_edges
- TLS: no verification run names the_settings_of_a_server_and_a_character

## Verification runs

- exit 0: `cargo nextest run -p mu-core --locked -E 'test(filter) | test(retain) | test(pattern)'`
- exit 0: `cargo nextest run -p mu-core --locked -E 'test(beipmu)'`
- exit 0: `cargo nextest run -p mu-core --locked -E 'test(equal_names_of_one_server)'`
- exit 0: `cargo nextest run -p mu-cli --locked -E 'binary(world_import) | test(world_import)'`
- exit 0: `mise run lint:changes`
- exit 0: `mise run check`
- exit 0: `cargo nextest run -p mu-core --locked -E 'test(/(^|::)the_filter_with_include_and_exclude$/)'`
- exit 0: `cargo nextest run -p mu-core --locked -E 'test(/(^|::)the_filter_ignores_case$/)'`
- exit 0: `cargo nextest run -p mu-core --locked -E 'test(/(^|::)the_filter_changes_no_id$/)'`
- exit 0: `cargo nextest run -p mu-core --locked -E 'test(/(^|::)retain_drops_the_notes_of_a_world_left_out$/)'`
- exit 0: `cargo nextest run -p mu-core --locked -E 'test(/(^|::)a_pattern_with_no_match_is_reported$/)'`
- exit 0: `cargo nextest run -p mu-core --locked -E 'test(/(^|::)a_match_past_the_limit_leaves_the_world_out$/)'`
- exit 0: `cargo nextest run -p mu-core --locked -E 'test(/(^|::)a_pattern_that_does_not_compile_names_its_side$/)'`
- exit 0: `cargo nextest run -p mu-core --locked -E 'test(/(^|::)each_no_login_names_its_reason$/)'`
- exit 0: `cargo nextest run -p mu-core --locked -E 'test(/(^|::)each_anti_idle_note_names_its_reason$/)'`
- exit 0: `cargo nextest run -p mu-core --locked -E 'test(/(^|::)equal_names_of_one_server$/)'`
- exit 0: `cargo nextest run -p mu-core --locked -E 'test(/(^|::)the_anti_idle_minutes_at_the_limits$/)'`
- exit 0: `cargo nextest run -p mu-core --locked -E 'test(/(^|::)an_anti_idle_line_that_holds_the_password_is_not_imported$/)'`
- exit 0: `cargo nextest run -p mu-core --locked -E 'test(/(^|::)a_character_with_no_name_gives_no_login$/)'`
- exit 0: `cargo nextest run -p mu-cli --locked -E 'test(/(^|::)an_excluded_world_is_not_added$/)'`
- exit 0: `cargo nextest run -p mu-cli --locked -E 'test(/(^|::)include_and_exclude_choose_the_worlds$/)'`
- exit 0: `cargo nextest run -p mu-cli --locked -E 'test(/(^|::)a_world_that_is_left_out_is_not_named$/)'`
- exit 0: `cargo nextest run -p mu-cli --locked -E 'test(/(^|::)a_bad_pattern_stops_before_the_file$/)'`
- exit 0: `cargo nextest run -p mu-cli --locked -E 'test(/(^|::)a_pattern_that_matches_nothing_warns$/)'`
- exit 0: `cargo nextest run -p mu-cli --locked -E 'test(/(^|::)a_filter_that_leaves_out_every_world_reaches_no_server$/)'`
- exit 0: `cargo nextest run -p mu-cli --locked -E 'test(/(^|::)a_dry_run_shows_only_the_filtered_worlds$/)'`
- exit 0: `cargo nextest run -p mu-cli --locked -E 'test(/(^|::)a_dry_run_reaches_no_server_and_writes_nothing$/)'`
- exit 0: `cargo nextest run -p mu-cli --locked -E 'test(/(^|::)no_output_and_no_file_holds_a_password$/)'`
- exit 0: `cargo nextest run -p mu-cli --locked -E 'test(/(^|::)each_setting_of_a_server_and_a_character$/)'`

## Dropped

None.

## Lens notes

- verify: All six tasks of apply.json are done, and all 29 verification runs exited 0.
- verify: The rows R-1 to R-13 of prior.json are plan-phase rows marked fixed; each defect is gone at head (spec scenario and guide paragraph for equal ids, `^beta` in the scenario, stdout and fingerprint checks in a_world_that_is_left_out_is_not_named, the singular count line, the backtrack test, the missing-file test for both flags, two-check reason cases, the shared build() of compile and compile_folded, and the every-world-left-out scenario and test).
- verify: Waits: the new binary tests rely on ServerBuilder::start, which waits for the serving line of the server process itself, and on the exit of the mu child; no wait relies on a signal of another component.
- verify: Invariants I1, I2 and I3 are enforced at the paths that design.md names, and their tests exist.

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
| R-15 | 4 | 4 | blocker | in-change | unmet-requirement | ["path","crates/mu-core/src/import/mod.rs",127] | fixed | c5936aabf9c836386e7989c538e07fe00614167e | 4 |  | severity? should-fix 0.60 | Filter::takes leaves out a world whenever any pattern fails at run time, also a failed include pattern when another include pattern already matched and no exclude pattern matched or failed. Such a world is decided by the rule, and the requirement says to take it. Input: a server named with 60 `a`, the character Aria, and `--include aria --include '^(a\|aa)+\\1b'`: `aria` matches, the second include passes the backtrack limit (as a_match_past_the_limit_leaves_the_world_out shows on the same id shape), and the world is left out. |
| R-16 | 4 | 4 | should-fix | in-change | false-test | ["path","crates/mu-core/src/import/beipmu/tests.rs",257] | fixed | c5936aabf9c836386e7989c538e07fe00614167e | 4 |  |  | The scenarios name the stderr message of an empty anti-idle line and of a time out of range, but the only tests of those two reasons assert the AntiIdleReason enum. No test asserts the texts `it is empty` and `its time is no number or over 1440 minutes`, so a wrong Display arm for Empty or Time passes. no_output_and_no_file_holds_a_password, which I1 and task 2.1 name as the test with one world of each reason, has no world for these two reasons. |
| R-17 | 4 | 4 | should-fix | in-change | drift | ["artifact",["design.md","D1: The filter is a type of the import module of mu-core"],"compiles each pattern, and `Filter::keeps(id)`"] | fixed | c5936aabf9c836386e7989c538e07fe00614167e | 4 |  |  | D1 names `Filter::keeps(id)` as the call that answers for one id. The code has no keeps: the public API is the generic Filter::retain over a list, with a private takes that also needs the match and failure flags. design.md records no deviation. |
| R-18 | 4 | 4 | should-fix | in-change | unmet-requirement | ["artifact",["review","not-run"],"The base file"] | refuted | The covering tests exist and pass at head; the controller ran them for round 5, so verification-runs.txt of that round names each one |  |  |  | covered row 'The base file' has no verification run |
| R-19 | 4 | 4 | should-fix | in-change | unmet-requirement | ["artifact",["review","not-run"],"Two characters of one server"] | refuted | The covering tests exist and pass at head; the controller ran them for round 5, so verification-runs.txt of that round names each one |  |  |  | covered row 'Two characters of one server' has no verification run |
| R-20 | 4 | 4 | should-fix | in-change | unmet-requirement | ["artifact",["review","not-run"],"A long name and a name with no letter"] | refuted | The covering tests exist and pass at head; the controller ran them for round 5, so verification-runs.txt of that round names each one |  |  |  | covered row 'A long name and a name with no letter' has no verification run |
| R-21 | 4 | 4 | should-fix | in-change | unmet-requirement | ["artifact",["review","not-run"],"A host that the import cannot use"] | refuted | The covering tests exist and pass at head; the controller ran them for round 5, so verification-runs.txt of that round names each one |  |  |  | covered row 'A host that the import cannot use' has no verification run |
| R-22 | 4 | 4 | should-fix | in-change | unmet-requirement | ["artifact",["review","not-run"],"A password in the connect string"] | refuted | The covering tests exist and pass at head; the controller ran them for round 5, so verification-runs.txt of that round names each one |  |  |  | covered row 'A password in the connect string' has no verification run |
| R-23 | 4 | 4 | should-fix | in-change | unmet-requirement | ["artifact",["review","not-run"],"A delayed login"] | refuted | The covering tests exist and pass at head; the controller ran them for round 5, so verification-runs.txt of that round names each one |  |  |  | covered row 'A delayed login' has no verification run |
| R-24 | 4 | 4 | should-fix | in-change | unmet-requirement | ["artifact",["review","not-run"],"A guest login"] | refuted | The covering tests exist and pass at head; the controller ran them for round 5, so verification-runs.txt of that round names each one |  |  |  | covered row 'A guest login' has no verification run |
| R-25 | 4 | 4 | should-fix | in-change | unmet-requirement | ["artifact",["review","not-run"],"A password that the line holds twice"] | refuted | The covering tests exist and pass at head; the controller ran them for round 5, so verification-runs.txt of that round names each one |  |  |  | covered row 'A password that the line holds twice' has no verification run |
| R-26 | 4 | 4 | should-fix | in-change | unmet-requirement | ["artifact",["review","not-run"],"TLS"] | refuted | The covering tests exist and pass at head; the controller ran them for round 5, so verification-runs.txt of that round names each one |  |  |  | covered row 'TLS' has no verification run |
| R-27 | 4 | 4 | blocker | in-change | unmet-requirement | ["artifact",["review","requirement"],"A filter chooses the worlds by their id"] | fixed | c5936aabf9c836386e7989c538e07fe00614167e | 4 |  |  | the requirement 'A filter chooses the worlds by their id' is PARTIAL: The sentence "the import SHALL take only each world whose id matches an include pattern ... and whose id matches no exclude pattern" fails for `--include aria --include '^(a\|aa)+\\1b'` on a world `<60 a>/aria`: `aria` matches and no exclude is given, but the second include fails at run time and takes sets the world out (ver-1). Every scenario holds and has a test that fails without it. |
| R-28 | 4 | 4 | blocker | in-change | unmet-requirement | ["artifact",["review","requirement"],"The import takes the connection settings"] | fixed | c5936aabf9c836386e7989c538e07fe00614167e | 4 |  |  | the requirement 'The import takes the connection settings' is PARTIAL: The code holds. Two scenario messages have no test that fails without them: for `An anti-idle line that mu cannot use` with an empty IdleString, and for `The limits of the anti-idle time` with 1441, only the enum is asserted, so a wrong text for AntiIdleReason::Empty or ::Time passes every test (ver-2). |

## Reviewed files

| path | content |
|---|---|
| .changes/unreleased/Added-20261214-110911.718.yaml | f72278fdd0b6624bb09b22d883089caaa394ab83 |
| crates/mu-cli/src/world_import.rs | fb8f6f2ecaf7e76114e0e332af8c74746858a890 |
| crates/mu-cli/tests/world_import.rs | b320f7aa11642c00664b44c8af32d7631a832c06 |
| crates/mu-core/src/import/beipmu.rs | 58bdd628e9cb4c058a8e97dfbd43ab88a68e4e0f |
| crates/mu-core/src/import/beipmu/tests.rs | 50bf695e25428e641b33092da56eaa82592e136f |
| crates/mu-core/src/import/mod.rs | 019a2ca75b94aa4b0908686ed9cce2702cace7ed |
| crates/mu-core/src/rules.rs | baa45311f0716da5f7339652030b6e29a8d6339a |
| docs/src/content/docs/guides/configuration.md | 936dfd39156b4941bdc16221d578cefd1b1d2481 |
| openspec/changes/beipmu-import-filter/.openspec.yaml | 004162079897230fab72af25bba6d7bb4f35579e |
| openspec/changes/beipmu-import-filter/clarify.md | 999d1320fc3100932844a321cc2e67df6c95cd29 |
| openspec/changes/beipmu-import-filter/design.md | daa5b1a51d74be59d9c102c9386afc506667abe8 |
| openspec/changes/beipmu-import-filter/proposal.md | 1a3407bdc424a11d9d03d2c73f4c14f5f3b22721 |
| openspec/changes/beipmu-import-filter/specs/world-import/spec.md | b41fc66c8fcae55cd7f286fc8f6b51fcb219a99b |
| openspec/changes/beipmu-import-filter/tasks.md | sha256:5bcae9df09e45614b2dbc21640a01c5d25aa03bb6889e663c5ab81cfb93b5a5f |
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
