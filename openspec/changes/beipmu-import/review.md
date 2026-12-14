---
verdict: changes-requested
phase: plan
reviewed_at: 2026-12-14T12:35:59+00:00
head: cc7606a5afc591631a9975e653362937a67c41d8
round: 1
next_id: 15
lenses:
  spec-lint: ok
  plan-approach: ok
  plan-fit: ok
  plan-edges: ok
  verify: not-applicable
  second-opinion: not-applicable
---
# Review

## Questions

- osr-plan-approach: Does the goal's 'The design covers both connections and rules or triggers' ask this change's design for the mapping of BeipMU triggers to mu rules, or only for a parse that keeps the trigger scopes for a later change?
- osr-plan-edges: Does the pin question accept `Y` and `YES` (any case) or only lowercase `y` and `yes`?

## Intent

| item | source | requirements |
|---|---|---|
| An import reads the configuration of BeipMU and writes the worlds of mu. | goal | The import makes one world for each character; The import changes no world that exists |
| Each imported world connects with no hand edit of its connection settings. | goal | The import makes one world for each character; The login comes from the connect string; The import takes the connection settings; The import asks before it pins a certificate |
| The import does not copy a password into a file. | goal | A password goes only to the secret store |
| The import puts passwords into the secret store. | goal | A password goes only to the secret store |
| The design covers both connections and rules or triggers. | goal | none |
| The work starts with connections, and it leaves room for rules and triggers. | goal | The import makes one world for each character; The import takes the connection settings; The import reports what it does not take |
| A new command, `mu world import beipmu <FILE>`, reads a BeipMU configuration and adds one world for each character, through the server. | what-changes | The import makes one world for each character |
| The login of a world comes from the connect string of the character. A password goes to the secret store of the server, and no file holds it. | what-changes | The login comes from the connect string; A password goes only to the secret store |
| The import takes the host, the port, TLS, the character set, the anti-idle line and the connect at start. | what-changes | The import makes one world for each character; The import takes the connection settings |
| For a TLS game whose certificate the roots reject, the import shows the fingerprint and asks before it pins it. | what-changes | The import asks before it pins a certificate |
| `--dry-run` shows the plan. It reaches no server and writes nothing. | what-changes | A dry run writes nothing |
| The import reports what it does not take. | what-changes | The import reports what it does not take |
| The call `AddWorld` takes more optional fields, so that it can write these settings. | what-changes | The import takes the connection settings; The login comes from the connect string |

## Findings

| id | lens | severity | scope | claim | evidence | action | mark | judge | consequence |
|---|---|---|---|---|---|---|---|---|---|
| R-1 | plan-approach | blocker | in-change | The goal asks the design to cover rules or triggers as well as connections. No requirement and no decision says how a BeipMU trigger or alias becomes a mu rule. The design only promises a parse that a later change can use. | .openspec.yaml > goal — "The design covers both connections and rules or triggers." | Add a decision to design.md that names the BeipMU trigger and alias fields a later change reads and the mu rule fields (crates/mu-core/src/rules.rs) each one maps to, with the parts that have no equal. Then carry the goal part by a requirement, or record in clarify.md the owner's answer that a design decision alone covers it. |  | severity? should-fix 0.83 | unmet-requirement |
| R-2 | plan-approach | blocker | in-change | The scenario expects the game id `g-4-winds`, but no decision states the id rule. The proposal's rule turns `4 Winds` into `4-winds`, which is no id part because a part must start with a letter. No artifact creates the `g-` prefix. | specs/world-import/spec.md > Scenario: Names that are no ids — "**THEN** the games are `alpha-mush`, `alpha-mush-2` and `g-4-winds`" | State the id rule in a decision, and name that decision in the requirement map row. The rule covers the lowercase, the runs of other characters, the `g-` prefix for a game part that does not start with a letter (and the prefix for such a character part), the 64-character cap and `-2`. Make the proposal table agree. |  |  | unmet-requirement |
| R-3 | plan-edges | should-fix | in-change | ped-1: I1 is guarded only on the template. The login name and the world id are written to files and to stdout, and nothing refuses them when they hold the password text, as in `connect guest guest`.; ped-2: The D4 test for a template that holds the password has no edge values. An empty `Password` is held by every text, and a short password such as `pass` or `co` is held by the placeholders or the connect word, so a valid login is refused. | design.md > D4: A login needs a password that the import can separate — "A template that holds the password text is refused too." | ped-1: Extend the D4 guard to the login name and to the world id (give no login when either holds the password), and add the unit test `a_name_equal_to_the_password_gives_no_login` in task 1.1, with `Connect="connect guest guest"` and `Connect="connect Aria aria"`, run by `cargo nextest run -p mu-core --locked -E 'test(beipmu)'`.; ped-2: State in D4 that an empty `Password` counts as not set, and that the guard checks only the text outside the placeholders. Add the unit test `the_password_guard_edges` in task 1.1 for three cases: an empty `Password` (no login), a short password that is a substring of a placeholder name with the base connect line (a login), and a three-word line whose password word also appears elsewhere in the line (no login). Run it with `cargo nextest run -p mu-core --locked -E 'test(beipmu)'`. |  | severity? blocker 0.69 | wrong-behaviour |
| R-4 | plan-edges | should-fix | in-change | D4 form 2 accepts any third word as the password, so `connect %NAME% %PASSWORD%` with no `Password` fails form 1 and then matches form 2 with the literal `%PASSWORD%` as the password. The scenario wants no login. | design.md > D4: A login needs a password that the import can separate — "name (a word, a quoted name or `%NAME%`) and a password word" | State in D4 that a password word of form 2 must not be a `%...%` placeholder, and name the unit test `a_placeholder_is_no_password_word` in task 1.1 for `connect %NAME% %PASSWORD%` with no `Password`, asserting no login. |  |  | unmet-requirement |
| R-5 | plan-edges | should-fix | in-change | The proposal bounds the anti-idle seconds to 60 to 86400, but no scenario or task says what `IdleTimeout=0`, `1441`, a negative or a huge value does. The server check refuses 0 and 86460, so the whole world fails to add, and minutes times 60 can overflow a u32. | proposal.md > What Changes — "BeipMU minutes become `anti_idle.seconds`, from 60 to 86400" | Decide drop-and-report for a timeout outside 1 to 1440 minutes, and add the unit test `the_anti_idle_minutes_at_the_limits` in task 1.1 for `IdleTimeout` 0, 1, 1440, 1441, -1 and 4294967295, asserting 60 and 86400 at the ends and no anti-idle plus a note outside. |  | severity? blocker 0.77 | wrong-behaviour |
| R-6 | plan-edges | should-fix | in-change | The host parse is tested only for a missing port and a scheme. Port 0 passes a u16 parse and is then refused by the server as a failed add, and 65536, an empty host and an IPv6 literal have no planned result. | specs/world-import/spec.md > Scenario: A host that the import cannot use — "a server has a `Host` with no port, or with a scheme such as `yarn://`" | Add the unit test `the_host_and_port_at_the_limits` in task 1.1 for `h:0`, `h:1`, `h:65535`, `h:65536`, `:4201` and `[::1]:4201`, asserting that only 1 and 65535 give a world and that each refusal names the server. |  |  | wrong-behaviour |
| R-7 | plan-edges | should-fix | in-change | I4 is tested with `y`, `n` and the end of stdin only. Near-miss answers such as `Y`, `ye`, `yess`, ` yes` and `yes\\r\\n` have no test, and on a terminal the reused `password::ask` asks twice with no echo. | proposal.md > What Changes — "Only `y` or `yes` pins. Each other answer, and the end of stdin, leaves no pin" | Split the answer parse into a pure function of `crates/mu-cli/src/world_import.rs`, and add the unit test `only_y_or_yes_pins` for `y`, `yes`, `y\\r\\n`, `Y`, `YES`, `ye`, `yess`, ` yes`, empty and EOF, run by `cargo nextest run -p mu-cli --locked -E 'test(only_y_or_yes_pins)'`. Read one echoed line on a terminal. |  |  | wrong-behaviour |
| R-8 | plan-edges | should-fix | in-change | The id rule has no limit test. A name of 63 or 64 characters plus `-2` passes 64, a name of only symbols or non-ASCII letters maps to an empty or leading-dash part, and the `g-` prefix is stated for a game but not for a character. | crates/mu-config/src/world_id.rs:61 — "holds 1 to 64 characters of a-z, 0-9 and '-', and starts with a letter" | State in D2 how a long name is cut before the suffix, what an empty part becomes, and the prefix of a character that starts with a digit. Add the unit test `ids_at_the_limits` in task 1.1 for 64 and 65 letters, 64 letters twice (suffix), `!!!`, `Ærø`, ` Alpha` and the character `7th Son`, asserting `is_part` on each result. |  |  | wrong-behaviour |
| R-9 | plan-edges | should-fix | in-change | The existing-game test of task 2.1 names no side of the D8 equality. The import always sends `extends` and a `charset`, so a game made by `mu world add` with no charset (tinymux gives utf-8) or with `--type pennmush` refuses each imported character of a server with no `Encoding`. | design.md > D8: AddWorld takes the settings as optional fields — "equal its values, as `host` does." | Decide whether the import sends `extends` and `charset` for a game that `ListWorlds` shows, and add server tests in task 2.1 for an existing game with: equal charset, charset only from its type, a pin and none in the request, no pin and a pin in the request, `UTF-8` and `utf-8`. |  |  | wrong-behaviour |
| R-10 | plan-edges | should-fix | in-change | Task 4.1 promises a binary test for a certificate that the roots accept, but the built binary trusts only the system roots, which trust no test certificate. Task 3.1 proves only the check's result, not that the command asks nothing and writes no pin. | specs/world-import/spec.md > Scenario: A certificate that the roots accept — "the import asks nothing and writes no pin" | Give the pin step of `crates/mu-cli/src/world_import.rs` the check result as an input, and add the unit test `a_trusted_game_asks_nothing` that feeds a trusted result with stdin `y` and asserts no prompt was written and the request has no `tls_pin`. Name it in task 4.1. |  |  | unmet-requirement |
| R-11 | plan-fit | should-fix | in-change | world_import.rs is to follow the store check of world.rs, which is inline in the private fn add and cannot be called, so the new module gets a second copy of it. | design.md > Reuse — "the calls, the store check and the report of `crates/mu-cli/src/world.rs`" | Say in Reuse, and in task 4.1, that the check of `add` (world.rs:208-220) moves to one pub(crate) helper of world.rs that returns the reached server or the reason, and that `add` and the import both call it. Each caller keeps its own advice text. |  |  | drift |
| R-12 | plan-fit | should-fix | in-change | The yes/no read is planned as the password read, which on a terminal asks twice with no echo; the fitting helper is the private one-line reader first_line. | design.md > D6: The command checks the certificate and asks — "The command reads the answer from stdin, as `mu world password` reads a password." | Name `password::first_line`, made pub(crate), in D6 and Reuse: one echoed line of stdin also on a terminal, with `PromptError::Empty` read as no. Do not call `password::ask`, and do not write a second line-end trim. |  |  | wrong-behaviour |
| R-13 | plan-fit | should-fix | in-change | The import makes world ids but the plan names no existing id rule; a long server or character name gives a part over the 64-character limit that WorldId refuses. | design.md > Reuse — "`crates/mu-core/src/import/beipmu.rs` (new): the value checks of `crates/mu-core/src/world/check.rs`." | Name `crates/mu-config/src/world_id.rs` in the Reuse row of beipmu.rs: cut each slug with `mu_config::PART_MAX`, leaving room for the `g-` prefix and the `-2` suffix, and build each id through `WorldId::from_str`. Do not restate the rule or the number 64. |  |  | wrong-behaviour |
| R-14 | plan-edges | suggestion | in-change | The D6 check has no timeout. `open_tcp` leaves the timeout to its caller, so a TLS game that drops packets or never ends the handshake stops the import. The planned test covers only a closed port, which fails at once. | design.md > D6: The command checks the certificate and asks — "For each TLS game that has a world to add, the command connects one time" | Name a timeout for the D6 check, and add a test case `a_silent_game_times_out` in task 3.1 with a listener that accepts TCP and never answers, asserting the result 'not checked' within the timeout. |  | severity? should-fix 0.67 |  |

## Repeats

None.

## Accepted

None.

## Rounds

| round | phase | kind | head | digest | specs | verdict | new | repeats | regressions | resolved | decision |
|---|---|---|---|---|---|---|---|---|---|---|---|
| 1 | plan | pass | cc7606a5afc591631a9975e653362937a67c41d8 | d1699e29d9eb9afd5c23414a78748bbca2b509a4d006dd44c278c85c1e7dc9a0 | 7d0b495b3579 | changes-requested | 14 | 0 | 0 | 0 |  |

## Judge

judge: 28 questions, 0.001 USD

## Coverage matrix

| scenario | covered by | status | verified | added |
|---|---|---|---|---|

### Not run

Plan phase: no verification runs.

## Verification runs

None.

## Dropped

None.

## Lens notes

- plan-approach: The design's facts about BeipMU itself (src/Root.prp, src/ConfigParser.cpp, the Connections.Shortcuts layout, Host as host:port, IdleTimeout in minutes, KeyboardMacros2) are outside the repository, and this lens did not check them. tasks.md has no task that reads the BeipMU source before task 1.1 depends on those facts, as the third-party rule of the design instruction asks.
- plan-approach: The goal part 'it leaves room for rules and triggers' is carried by D2, which keeps each scope of the tree. The only requirement that touches it is the count of triggers. The fix of pap-1 can carry it too.
- plan-approach: Checked and holding at head: NewGame, NewLogin and character_text in crates/mu-core/src/world/new_files.rs; plan_add and check_game_flags in crates/mu-server/src/store/worlds.rs; TlsTransport and the fallback that gives the fingerprint in crates/mu-core/src/tls.rs; the stdin read of crates/mu-cli/src/password.rs; the store check of crates/mu-cli/src/world.rs; the Unix-socket-only server URL in crates/mu-cli/src/bootstrap.rs; check_new_password, which refuses a mask such as `**`; the login template with {login} and {password}; anti_idle.mode `idle`; charset names; the secrets guide line on mise run build.
- plan-edges: I1: No password of the BeipMU file is in a file of the configuration directory or in the output \| enforced at crates/mu-core/src/import/beipmu.rs (D4 template guard, D5 Secret) \| boundary test no_output_and_no_file_holds_a_password, base file only (ped-1, ped-2)
- plan-edges: I2: A parse error holds no text of the file \| enforced at crates/mu-core/src/import/beipmu.rs \| boundary test a_parse_error_names_only_the_line
- plan-edges: I3: The import replaces no file \| enforced at crates/mu-server/src/store/worlds.rs plan_add \| boundary test a_second_import_changes_nothing
- plan-edges: I4: The import writes a pin only after a yes \| enforced at crates/mu-cli/src/world_import.rs \| boundary test no_answer_leaves_no_pin, end of stdin only (ped-6)
- plan-edges: I5: Anti-idle seconds are from 60 to 86400 \| enforced at none in the import, server check accepts 1 to 86400 \| boundary test none (ped-4)
- plan-edges: I6: Each derived id is a valid WorldId part and is unique in the file \| enforced at crates/mu-core/src/import/beipmu.rs (planned) \| boundary test none named (ped-7)
- plan-edges: I7: A port is from 1 to 65535 \| enforced at the server (NewGame::new, check_fields) \| boundary test none in the import (ped-5)
- plan-edges: I8: A login template expanded with the name and the password equals the line that BeipMU sends \| enforced at crates/mu-core/src/import/beipmu.rs \| boundary test none named
- plan-edges: No enforcement point of this change exists yet as a script, so no probe was run. The existing checks are Rust functions, read only.
- plan-edges: Past 10 findings, these were left out: a property-candidate that every derived id passes is_part and is unique (proptest, as crates/mu-config/src/world_id.rs); a property-candidate for the login round trip of I8 (proptest, same example); an unlisted-edge where a new server with a colliding name earlier in the file shifts the -2 suffix onto an existing game, so a second import adds a duplicate world; an unlisted-edge where a new character of an already pinned game makes D6 ask again.
- plan-edges: The scenario 'A server that cannot store' can run only off macOS: server_config.rs gives macOS a Keychain store always, and tests/secret_verb.rs gates no_keychain with cfg(not(target_os = "macos")). CI runs ubuntu-latest too, so the proof exists there and not on a local macOS run.
- plan-fit: world.rs repeats the loop that warns each `reply.failures` notice (lines 271 and 291). The import's report should not add a third; a small shared fn in world.rs, taken with pfi-1, would cover all three.
- plan-fit: world.rs:254 holds a second, per-world form of the store check. pfi-1 is graded change-vs-repo because the import repeats only the server-level form of `add`.
- plan-fit: D6 reuses TlsTransport, but its connect returns only an io::Error; the fingerprint and the fallback cause are in PinningVerifier::fallback (crates/mu-core/src/tls.rs:404). The check of task 3.1 should take both from that verifier, not repeat is_fallback_cause or parse the refusal text.
- plan-fit: D5 (mu_core::Secret), D8 (NewGame, NewLogin, character_text, plan_add) and the anti-idle and charset checks name or fit existing code; no new library is needed.

## Ledger

| id | first | last | severity | scope | consequence | location | disposition | basis | fixed_after | override | judge | claim |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| R-1 | 1 | 1 | blocker | in-change | unmet-requirement | ["artifact",[".openspec.yaml","goal"],"The design covers both connections and rules or triggers."] |  |  |  |  | severity? should-fix 0.83 | The goal asks the design to cover rules or triggers as well as connections. No requirement and no decision says how a BeipMU trigger or alias becomes a mu rule. The design only promises a parse that a later change can use. |
| R-2 | 1 | 1 | blocker | in-change | unmet-requirement | ["artifact",["specs/world-import/spec.md","Scenario: Names that are no ids"],"**THEN** the games are `alpha-mush`, `alpha-mush-2` and `g-4-winds`"] |  |  |  |  |  | The scenario expects the game id `g-4-winds`, but no decision states the id rule. The proposal's rule turns `4 Winds` into `4-winds`, which is no id part because a part must start with a letter. No artifact creates the `g-` prefix. |
| R-3 | 1 | 1 | should-fix | in-change | wrong-behaviour | ["artifact",["design.md","D4: A login needs a password that the import can separate"],"A template that holds the password text is refused too."] |  |  |  |  | severity? blocker 0.69 | ped-1: I1 is guarded only on the template. The login name and the world id are written to files and to stdout, and nothing refuses them when they hold the password text, as in `connect guest guest`.; ped-2: The D4 test for a template that holds the password has no edge values. An empty `Password` is held by every text, and a short password such as `pass` or `co` is held by the placeholders or the connect word, so a valid login is refused. |
| R-4 | 1 | 1 | should-fix | in-change | unmet-requirement | ["artifact",["design.md","D4: A login needs a password that the import can separate"],"name (a word, a quoted name or `%NAME%`) and a password word"] |  |  |  |  |  | D4 form 2 accepts any third word as the password, so `connect %NAME% %PASSWORD%` with no `Password` fails form 1 and then matches form 2 with the literal `%PASSWORD%` as the password. The scenario wants no login. |
| R-5 | 1 | 1 | should-fix | in-change | wrong-behaviour | ["artifact",["proposal.md","What Changes"],"BeipMU minutes become `anti_idle.seconds`, from 60 to 86400"] |  |  |  |  | severity? blocker 0.77 | The proposal bounds the anti-idle seconds to 60 to 86400, but no scenario or task says what `IdleTimeout=0`, `1441`, a negative or a huge value does. The server check refuses 0 and 86460, so the whole world fails to add, and minutes times 60 can overflow a u32. |
| R-6 | 1 | 1 | should-fix | in-change | wrong-behaviour | ["artifact",["specs/world-import/spec.md","Scenario: A host that the import cannot use"],"a server has a `Host` with no port, or with a scheme such as `yarn://`"] |  |  |  |  |  | The host parse is tested only for a missing port and a scheme. Port 0 passes a u16 parse and is then refused by the server as a failed add, and 65536, an empty host and an IPv6 literal have no planned result. |
| R-7 | 1 | 1 | should-fix | in-change | wrong-behaviour | ["artifact",["proposal.md","What Changes"],"Only `y` or `yes` pins. Each other answer, and the end of stdin, leaves no pin"] |  |  |  |  |  | I4 is tested with `y`, `n` and the end of stdin only. Near-miss answers such as `Y`, `ye`, `yess`, ` yes` and `yes\\r\\n` have no test, and on a terminal the reused `password::ask` asks twice with no echo. |
| R-8 | 1 | 1 | should-fix | in-change | wrong-behaviour | ["path","crates/mu-config/src/world_id.rs",61] |  |  |  |  |  | The id rule has no limit test. A name of 63 or 64 characters plus `-2` passes 64, a name of only symbols or non-ASCII letters maps to an empty or leading-dash part, and the `g-` prefix is stated for a game but not for a character. |
| R-9 | 1 | 1 | should-fix | in-change | wrong-behaviour | ["artifact",["design.md","D8: AddWorld takes the settings as optional fields"],"equal its values, as `host` does."] |  |  |  |  |  | The existing-game test of task 2.1 names no side of the D8 equality. The import always sends `extends` and a `charset`, so a game made by `mu world add` with no charset (tinymux gives utf-8) or with `--type pennmush` refuses each imported character of a server with no `Encoding`. |
| R-10 | 1 | 1 | should-fix | in-change | unmet-requirement | ["artifact",["specs/world-import/spec.md","Scenario: A certificate that the roots accept"],"the import asks nothing and writes no pin"] |  |  |  |  |  | Task 4.1 promises a binary test for a certificate that the roots accept, but the built binary trusts only the system roots, which trust no test certificate. Task 3.1 proves only the check's result, not that the command asks nothing and writes no pin. |
| R-11 | 1 | 1 | should-fix | in-change | drift | ["artifact",["design.md","Reuse"],"the calls, the store check and the report of `crates/mu-cli/src/world.rs`"] |  |  |  |  |  | world_import.rs is to follow the store check of world.rs, which is inline in the private fn add and cannot be called, so the new module gets a second copy of it. |
| R-12 | 1 | 1 | should-fix | in-change | wrong-behaviour | ["artifact",["design.md","D6: The command checks the certificate and asks"],"The command reads the answer from stdin, as `mu world password` reads a password."] |  |  |  |  |  | The yes/no read is planned as the password read, which on a terminal asks twice with no echo; the fitting helper is the private one-line reader first_line. |
| R-13 | 1 | 1 | should-fix | in-change | wrong-behaviour | ["artifact",["design.md","Reuse"],"`crates/mu-core/src/import/beipmu.rs` (new): the value checks of `crates/mu-core/src/world/check.rs`."] |  |  |  |  |  | The import makes world ids but the plan names no existing id rule; a long server or character name gives a part over the 64-character limit that WorldId refuses. |
| R-14 | 1 | 1 | suggestion | in-change |  | ["artifact",["design.md","D6: The command checks the certificate and asks"],"For each TLS game that has a world to add, the command connects one time"] |  |  |  |  | severity? should-fix 0.67 | The D6 check has no timeout. `open_tcp` leaves the timeout to its caller, so a TLS game that drops packets or never ends the handshake stops the import. The planned test covers only a closed port, which fails at once. |
