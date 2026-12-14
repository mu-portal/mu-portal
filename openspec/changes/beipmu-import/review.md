---
verdict: approve
phase: plan
reviewed_at: 2026-12-14T12:49:59+00:00
head: f2b5714c477149db9929d6724743d26c9d261e5b
round: 2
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

## Repeats

None.

## Accepted

None.

## Rounds

| round | phase | kind | head | digest | specs | verdict | new | repeats | regressions | resolved | decision |
|---|---|---|---|---|---|---|---|---|---|---|---|
| 1 | plan | pass | cc7606a5afc591631a9975e653362937a67c41d8 | d1699e29d9eb9afd5c23414a78748bbca2b509a4d006dd44c278c85c1e7dc9a0 | 7d0b495b3579 | changes-requested | 14 | 0 | 0 | 0 |  |
| 2 | plan | check | f2b5714c477149db9929d6724743d26c9d261e5b | a62b54c8b3326dba886995cf552254fd1755e0962166e151c73db3f45c3194d5 | 58995ff78f4a | approve | 0 | 0 | 0 | 0 |  |

## Judge

judge: 0 questions, 0.000 USD

## Coverage matrix

| scenario | covered by | status | verified | added |
|---|---|---|---|---|

### Not run

Plan phase: no verification runs.

## Verification runs

None.

## Dropped

None.

## Ledger

| id | first | last | severity | scope | consequence | location | disposition | basis | fixed_after | override | judge | claim |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| R-1 | 1 | 1 | blocker | in-change | unmet-requirement | ["artifact",[".openspec.yaml","goal"],"The design covers both connections and rules or triggers."] | fixed | 0520591e59a59825efe701dc6b0ed3b58e755c39 | 1 |  | severity? should-fix 0.83 | The goal asks the design to cover rules or triggers as well as connections. No requirement and no decision says how a BeipMU trigger or alias becomes a mu rule. The design only promises a parse that a later change can use. |
| R-2 | 1 | 1 | blocker | in-change | unmet-requirement | ["artifact",["specs/world-import/spec.md","Scenario: Names that are no ids"],"**THEN** the games are `alpha-mush`, `alpha-mush-2` and `g-4-winds`"] | fixed | 0520591e59a59825efe701dc6b0ed3b58e755c39 | 1 |  |  | The scenario expects the game id `g-4-winds`, but no decision states the id rule. The proposal's rule turns `4 Winds` into `4-winds`, which is no id part because a part must start with a letter. No artifact creates the `g-` prefix. |
| R-3 | 1 | 1 | should-fix | in-change | wrong-behaviour | ["artifact",["design.md","D4: A login needs a password that the import can separate"],"A template that holds the password text is refused too."] | fixed | 0520591e59a59825efe701dc6b0ed3b58e755c39 | 1 |  | severity? blocker 0.69 | ped-1: I1 is guarded only on the template. The login name and the world id are written to files and to stdout, and nothing refuses them when they hold the password text, as in `connect guest guest`.; ped-2: The D4 test for a template that holds the password has no edge values. An empty `Password` is held by every text, and a short password such as `pass` or `co` is held by the placeholders or the connect word, so a valid login is refused. |
| R-4 | 1 | 1 | should-fix | in-change | unmet-requirement | ["artifact",["design.md","D4: A login needs a password that the import can separate"],"name (a word, a quoted name or `%NAME%`) and a password word"] | fixed | 0520591e59a59825efe701dc6b0ed3b58e755c39 | 1 |  |  | D4 form 2 accepts any third word as the password, so `connect %NAME% %PASSWORD%` with no `Password` fails form 1 and then matches form 2 with the literal `%PASSWORD%` as the password. The scenario wants no login. |
| R-5 | 1 | 1 | should-fix | in-change | wrong-behaviour | ["artifact",["proposal.md","What Changes"],"BeipMU minutes become `anti_idle.seconds`, from 60 to 86400"] | fixed | 0520591e59a59825efe701dc6b0ed3b58e755c39 | 1 |  | severity? blocker 0.77 | The proposal bounds the anti-idle seconds to 60 to 86400, but no scenario or task says what `IdleTimeout=0`, `1441`, a negative or a huge value does. The server check refuses 0 and 86460, so the whole world fails to add, and minutes times 60 can overflow a u32. |
| R-6 | 1 | 1 | should-fix | in-change | wrong-behaviour | ["artifact",["specs/world-import/spec.md","Scenario: A host that the import cannot use"],"a server has a `Host` with no port, or with a scheme such as `yarn://`"] | fixed | 0520591e59a59825efe701dc6b0ed3b58e755c39 | 1 |  |  | The host parse is tested only for a missing port and a scheme. Port 0 passes a u16 parse and is then refused by the server as a failed add, and 65536, an empty host and an IPv6 literal have no planned result. |
| R-7 | 1 | 1 | should-fix | in-change | wrong-behaviour | ["artifact",["proposal.md","What Changes"],"Only `y` or `yes` pins. Each other answer, and the end of stdin, leaves no pin"] | fixed | 0520591e59a59825efe701dc6b0ed3b58e755c39 | 1 |  |  | I4 is tested with `y`, `n` and the end of stdin only. Near-miss answers such as `Y`, `ye`, `yess`, ` yes` and `yes\\r\\n` have no test, and on a terminal the reused `password::ask` asks twice with no echo. |
| R-8 | 1 | 1 | should-fix | in-change | wrong-behaviour | ["path","crates/mu-config/src/world_id.rs",61] | fixed | 0520591e59a59825efe701dc6b0ed3b58e755c39 | 1 |  |  | The id rule has no limit test. A name of 63 or 64 characters plus `-2` passes 64, a name of only symbols or non-ASCII letters maps to an empty or leading-dash part, and the `g-` prefix is stated for a game but not for a character. |
| R-9 | 1 | 1 | should-fix | in-change | wrong-behaviour | ["artifact",["design.md","D8: AddWorld takes the settings as optional fields"],"equal its values, as `host` does."] | fixed | 0520591e59a59825efe701dc6b0ed3b58e755c39 | 1 |  |  | The existing-game test of task 2.1 names no side of the D8 equality. The import always sends `extends` and a `charset`, so a game made by `mu world add` with no charset (tinymux gives utf-8) or with `--type pennmush` refuses each imported character of a server with no `Encoding`. |
| R-10 | 1 | 1 | should-fix | in-change | unmet-requirement | ["artifact",["specs/world-import/spec.md","Scenario: A certificate that the roots accept"],"the import asks nothing and writes no pin"] | fixed | 0520591e59a59825efe701dc6b0ed3b58e755c39 | 1 |  |  | Task 4.1 promises a binary test for a certificate that the roots accept, but the built binary trusts only the system roots, which trust no test certificate. Task 3.1 proves only the check's result, not that the command asks nothing and writes no pin. |
| R-11 | 1 | 1 | should-fix | in-change | drift | ["artifact",["design.md","Reuse"],"the calls, the store check and the report of `crates/mu-cli/src/world.rs`"] | fixed | 0520591e59a59825efe701dc6b0ed3b58e755c39 | 1 |  |  | world_import.rs is to follow the store check of world.rs, which is inline in the private fn add and cannot be called, so the new module gets a second copy of it. |
| R-12 | 1 | 1 | should-fix | in-change | wrong-behaviour | ["artifact",["design.md","D6: The command checks the certificate and asks"],"The command reads the answer from stdin, as `mu world password` reads a password."] | fixed | 0520591e59a59825efe701dc6b0ed3b58e755c39 | 1 |  |  | The yes/no read is planned as the password read, which on a terminal asks twice with no echo; the fitting helper is the private one-line reader first_line. |
| R-13 | 1 | 1 | should-fix | in-change | wrong-behaviour | ["artifact",["design.md","Reuse"],"`crates/mu-core/src/import/beipmu.rs` (new): the value checks of `crates/mu-core/src/world/check.rs`."] | fixed | 0520591e59a59825efe701dc6b0ed3b58e755c39 | 1 |  |  | The import makes world ids but the plan names no existing id rule; a long server or character name gives a part over the 64-character limit that WorldId refuses. |
| R-14 | 1 | 1 | suggestion | in-change |  | ["artifact",["design.md","D6: The command checks the certificate and asks"],"For each TLS game that has a world to add, the command connects one time"] | fixed | 0520591e59a59825efe701dc6b0ed3b58e755c39 | 1 |  | severity? should-fix 0.67 | The D6 check has no timeout. `open_tcp` leaves the timeout to its caller, so a TLS game that drops packets or never ends the handshake stops the import. The planned test covers only a closed port, which fails at once. |
