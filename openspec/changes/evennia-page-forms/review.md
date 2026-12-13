---
verdict: approve-with-notes
phase: implementation
reviewed_at: 2026-12-13T17:44:11+00:00
head: 1c05739958214cc89547057b592abf41ec5e16f5
round: 2
next_id: 24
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
| R-6 | verify | should-fix | in-change | covered row 'The commands on TinyMUX' has no verification run | review > not-run — "The commands on TinyMUX" | run the covering test and record it in verification-runs.txt |  |  | unmet-requirement |
| R-7 | verify | should-fix | in-change | covered row 'The commands on AresMUSH' has no verification run | review > not-run — "The commands on AresMUSH" | run the covering test and record it in verification-runs.txt |  |  | unmet-requirement |
| R-8 | verify | should-fix | in-change | covered row 'The commands on Evennia' has no verification run | review > not-run — "The commands on Evennia" | run the covering test and record it in verification-runs.txt |  |  | unmet-requirement |
| R-9 | verify | should-fix | in-change | covered row 'A pose with no space and no name on Evennia' has no verification run | review > not-run — "A pose with no space and no name on Evennia" | run the covering test and record it in verification-runs.txt |  |  | unmet-requirement |
| R-10 | verify | should-fix | in-change | covered row 'Lines of Evennia' has no verification run | review > not-run — "Lines of Evennia" | run the covering test and record it in verification-runs.txt |  |  | unmet-requirement |
| R-11 | verify | should-fix | in-change | covered row 'Pages of Evennia in a MUSH form' has no verification run | review > not-run — "Pages of Evennia in a MUSH form" | run the covering test and record it in verification-runs.txt |  |  | unmet-requirement |
| R-12 | verify | should-fix | in-change | covered row 'Sent pages of Evennia in a MUSH form' has no verification run | review > not-run — "Sent pages of Evennia in a MUSH form" | run the covering test and record it in verification-runs.txt |  |  | unmet-requirement |
| R-13 | verify | should-fix | in-change | covered row 'Lines of AresMUSH' has no verification run | review > not-run — "Lines of AresMUSH" | run the covering test and record it in verification-runs.txt |  |  | unmet-requirement |
| R-14 | verify | should-fix | in-change | covered row 'Pages of TinyMUX' has no verification run | review > not-run — "Pages of TinyMUX" | run the covering test and record it in verification-runs.txt |  |  | unmet-requirement |
| R-15 | verify | should-fix | in-change | covered row 'Pages of PennMUSH' has no verification run | review > not-run — "Pages of PennMUSH" | run the covering test and record it in verification-runs.txt |  |  | unmet-requirement |
| R-16 | verify | should-fix | in-change | covered row 'Pages of RhostMUSH' has no verification run | review > not-run — "Pages of RhostMUSH" | run the covering test and record it in verification-runs.txt |  |  | unmet-requirement |
| R-17 | verify | should-fix | in-change | covered row 'Pages of Evennia' has no verification run | review > not-run — "Pages of Evennia" | run the covering test and record it in verification-runs.txt |  |  | unmet-requirement |
| R-18 | verify | should-fix | in-change | covered row 'Pages of AresMUSH' has no verification run | review > not-run — "Pages of AresMUSH" | run the covering test and record it in verification-runs.txt |  |  | unmet-requirement |
| R-19 | verify | should-fix | in-change | covered row 'Lines that are not pages' has no verification run | review > not-run — "Lines that are not pages" | run the covering test and record it in verification-runs.txt |  |  | unmet-requirement |
| R-20 | verify | should-fix | in-change | covered row 'Lines that are not pages on the other servers' has no verification run | review > not-run — "Lines that are not pages on the other servers" | run the covering test and record it in verification-runs.txt |  |  | unmet-requirement |
| R-21 | verify | should-fix | in-change | covered row 'Lines that are not pages on RhostMUSH' has no verification run | review > not-run — "Lines that are not pages on RhostMUSH" | run the covering test and record it in verification-runs.txt |  |  | unmet-requirement |
| R-22 | verify | should-fix | in-change | covered row 'Lines that are not pages on Evennia' has no verification run | review > not-run — "Lines that are not pages on Evennia" | run the covering test and record it in verification-runs.txt |  |  | unmet-requirement |
| R-23 | verify | should-fix | in-change | covered row 'Lines that are not pages on AresMUSH' has no verification run | review > not-run — "Lines that are not pages on AresMUSH" | run the covering test and record it in verification-runs.txt |  |  | unmet-requirement |

## Repeats

None.

## Accepted

None.

## Rounds

| round | phase | kind | head | digest | specs | verdict | new | repeats | regressions | resolved | decision |
|---|---|---|---|---|---|---|---|---|---|---|---|
| 1 | plan | pass | 9047e6622bd3a5602a134d4209cdd0f3b53ef66f | 708dfb8c9d80fbccfd8293495977e77dda307f8ef872f504d6c735c8d7ed91b4 | 83a799f812ac | approve-with-notes | 5 | 0 | 0 | 0 |  |
| 2 | implementation | pass | 1c05739958214cc89547057b592abf41ec5e16f5 | 6fad190f920886a293263ed10803083382b8754f33bcb296e249b8def519cada | 83a799f812ac | approve-with-notes | 18 | 0 | 0 | 5 |  |

## Judge

judge: 0 questions, 0.000 USD

## Requirements

| requirement | grade | evidence | reason | round |
|---|---|---|---|---|
| The commands in their TinyMUX form reach each live game | MET | crates/mu-core/src/world/types/evennia/mux-page.lua:10 — "local page = mux.page((string.gsub(line, "%s+", " x=", 1)))"; crates/mu-core/src/world/types/evennia/mux-page.lua:12 — "return "page :" .. page.text"; crates/mu-server/tests/live_games.rs:216 — "line: "p ;'s mux-page-10","; crates/mu-server/tests/live_games.rs:217 — "shows: "admin 's mux-page-10","; crates/mu-server/tests/live_games.rs:368 — "event.kind == EventKind::Line && text.contains(shows) && !text.contains(line)" |  | 2 |
| Evennia gets a pose to the last accounts paged | MET | crates/mu-core/src/world/types/evennia/mux-page.lua:10 — "local page = mux.page((string.gsub(line, "%s+", " x=", 1)))"; crates/mu-core/src/world/types/evennia/mux-page.lua:12 — "return "page :" .. page.text"; crates/mu-core/src/world/types/evennia/mux-page.lua:20 — "return pose_to_the_last(line)"; crates/mu-core/src/lua/mux.lua:41 — "local word, rest = string.match(line, "^(%a+)%s+(.*)$")"; crates/mu-cli/tests/world_input.rs:863 — "fn pages_with_a_pose_and_no_name_on_evennia() {"; crates/mu-cli/tests/world_input.rs:879 — ""page ;'s,a = b","; crates/mu-cli/tests/world_input.rs:57 — "assert_eq!((status, errors), (Some(0), Vec::new()));"; crates/mu-cli/tests/world_input.rs:915 — "prop_assert_eq!(lines_of(&of_type("evennia"), &given), expected);" |  | 2 |
| The patterns of Evennia and AresMUSH find a sender | MET | crates/mu-core/src/world/types/evennia.toml:13 — "'''^From afar(?:,? \\([^)]*\\))?, ([^,:="()\\[\\]“”]+?) pages: ''',"; crates/mu-core/src/world/types/evennia.toml:14 — "'''^From afar(?:,? \\([^)]*\\))?, (?:to [^:]+: )?([^\\s,:="()\\[\\]“”]+?)(?:'s)?(?=[\\s,.!?;:]\|$)''',"; crates/mu-core/src/world/types/aresmush.toml:12 — "'''^<PM> \\(to [^)]*\\) ([^\\s,:="()\\[\\]“”]+?)(?:'s)?(?=[\\s,.!?;:]\|$)''',"; crates/mu-cli/tests/world_config.rs:3404 — "("From afar, (To Aria and Carol), Jo Ann pages: hi", "Jo Ann"),"; crates/mu-cli/tests/world_config.rs:3417 — "("To (Bob, Carol) you paged: 'hi'", ""),"; crates/mu-cli/tests/world_config.rs:3385 — "("Account Jo Ann pages: Jo Ann waves", "Jo Ann"),"; crates/mu-cli/tests/world_config.rs:3428 — "("<PM> (to Aria<DND>, Carol<3m>) Bob waves.", "Bob")," |  | 2 |
| A default rule finds each page | MET | crates/mu-core/src/world/types/evennia.toml:21 — "\|You paged [^:]+? with: '\|To \\([^)]*\\) you paged: '\|Long distance to [^:]+: )'''"; crates/mu-core/src/world/types/tinymux.toml:19 — "\|From afar, \|You paged [^:]+? with [‘']\|Long distance to [^:]+: \|You page [^:"]+\\.$)'''"; crates/mu-core/src/world/types/aresmush.toml:17 — "pattern = '''^<PM> \\(to '''"; crates/mu-cli/tests/world_config.rs:3016 — "("To (Bob, Carol) you paged: 'hi'", "pages,main"),"; crates/mu-cli/tests/world_config.rs:3013 — ""From afar, (To Aria and Carol), Bob pages: hi","; crates/mu-cli/tests/world_config.rs:2858 — "assert_eq!(first_fields(&match_lines(&config, &texts)), expected);"; crates/mu-cli/tests/world_config.rs:3079 — "("You are not allowed to page Bob.", "main")," |  | 2 |

## Coverage matrix

| scenario | covered by | status | verified | added |
|---|---|---|---|---|
| The commands on TinyMUX | crates/mu-server/tests/live_games.rs: tinymux (TINYMUX.commands through commands(), p wizard=:mux-page-4 through pages()) | covered | not-run | 2 |
| The commands on AresMUSH | crates/mu-server/tests/live_games.rs: aresmush (ARESMUSH.commands, p Headwiz,Headwiz=:mux-page-4 shows You can't PM just yourself.) | covered | not-run | 2 |
| The commands on Evennia | crates/mu-server/tests/live_games.rs: evennia (EVENNIA.commands with p ;'s mux-page-10 shows admin 's mux-page-10, pages and refused) | covered | not-run | 2 |
| A pose with no space and no name on Evennia | crates/mu-cli/tests/world_input.rs: pages_with_a_pose_and_no_name_on_evennia | covered | not-run | 2 |
| Lines of Evennia | crates/mu-cli/tests/world_config.rs: names_of_evennia | covered | not-run | 2 |
| Pages of Evennia in a MUSH form | crates/mu-cli/tests/world_config.rs: mush_pages_of_evennia | covered | not-run | 2 |
| Sent pages of Evennia in a MUSH form | crates/mu-cli/tests/world_config.rs: sent_mush_pages_of_evennia | covered | not-run | 2 |
| Lines of AresMUSH | crates/mu-cli/tests/world_config.rs: names_of_aresmush | covered | not-run | 2 |
| Pages of TinyMUX | crates/mu-cli/tests/world_config.rs: pages_of_tinymux | covered | not-run | 2 |
| Pages of PennMUSH | crates/mu-cli/tests/world_config.rs: pages_of_pennmush | covered | not-run | 2 |
| Pages of RhostMUSH | crates/mu-cli/tests/world_config.rs: pages_of_rhostmush | covered | not-run | 2 |
| Pages of Evennia | crates/mu-cli/tests/world_config.rs: pages_of_evennia | covered | not-run | 2 |
| Pages of AresMUSH | crates/mu-cli/tests/world_config.rs: pages_of_aresmush | covered | not-run | 2 |
| Lines that are not pages | crates/mu-cli/tests/world_config.rs: lines_that_are_not_pages | covered | not-run | 2 |
| Lines that are not pages on the other servers | crates/mu-cli/tests/world_config.rs: lines_that_are_not_pages_on_the_other_servers | covered | not-run | 2 |
| Lines that are not pages on RhostMUSH | crates/mu-cli/tests/world_config.rs: lines_that_are_not_pages_on_rhostmush | covered | not-run | 2 |
| Lines that are not pages on Evennia | crates/mu-cli/tests/world_config.rs: lines_that_are_not_pages_on_evennia | covered | not-run | 2 |
| Lines that are not pages on AresMUSH | crates/mu-cli/tests/world_config.rs: lines_that_are_not_pages_on_aresmush | covered | not-run | 2 |

### Not run

- The commands on TinyMUX: no verification run names tinymux (TINYMUX.commands through commands()
- The commands on AresMUSH: no verification run names this row
- The commands on Evennia: no verification run names this row
- A pose with no space and no name on Evennia: no verification run names this row
- Lines of Evennia: no verification run names this row
- Pages of Evennia in a MUSH form: no verification run names this row
- Sent pages of Evennia in a MUSH form: no verification run names this row
- Lines of AresMUSH: no verification run names this row
- Pages of TinyMUX: no verification run names this row
- Pages of PennMUSH: no verification run names this row
- Pages of RhostMUSH: no verification run names this row
- Pages of Evennia: no verification run names this row
- Pages of AresMUSH: no verification run names this row
- Lines that are not pages: no verification run names this row
- Lines that are not pages on the other servers: no verification run names this row
- Lines that are not pages on RhostMUSH: no verification run names this row
- Lines that are not pages on Evennia: no verification run names this row
- Lines that are not pages on AresMUSH: no verification run names this row

## Verification runs

- exit 0: `cargo nextest run -p mu-cli --test world_input --locked`
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked`
- exit 0: `mise run test:games`
- exit 0: `mise run docs:check`
- exit 0: `mise run check`

## Dropped

None.

## Lens notes

- verify: The new Evennia case p ;'s mux-page-10 follows p admin=;'s mux-page-5 in EVENNIA.commands, and commands() waits for the answer of each line before it sends the next, so the last account paged is admin when the new line reaches the game.
- verify: Without the rewrite of mux-page.lua the line reaches Evennia as typed; Evennia has no command p, and no other script of the type (mux-pose.lua, mux-whisper.lua) reads a line that starts with p, so no other code gives admin 's mux-page-10.
- verify: mise run test:games ran the ignored live tests with --run-ignored only and exited 0, per verification-runs.txt.
- verify: Decisions D1, D2 and D3 match the code at head: mux-page.lua line 10 puts a stand-in name and = after the command word; evennia.toml lines 13-14 take From afar(?:,? (...))?, in both name patterns, the rule keeps its From afar branch, and line 21 adds the To (...) you paged: ' branch.
- verify: unlisted-edge: a line with leading spaces such as '  p ;x' gets the stand-in at the leading run of spaces in mux-page.lua line 10, so mux.page reads no command word and the line passes as typed. No scenario of this batch covers it.
- verify: The guard `string.find(line, "=", 1, true)` in pose_to_the_last (mux-page.lua line 7) cannot change a result: a line of the WHEN form with a `=` always has a name before the `=` that starts with `;`, so mux.page reads it in on_input first. The scenario line `p ;'s a=b` is produced by mux.page at line 18, not by the guard. Defensive code, no finding.
- verify: The clause 'Each other line that mux.page does not read SHALL pass as typed' is read here as a clause about the page script: the other scripts of evennia still rewrite lines that mux.page does not read, such as `;'s here` to `:'s here` (poses_on_evennia), as other requirements ask.
- verify: pose_to_the_last returns a line only when the text before the first run of spaces is the command word p or page and the text after that run starts with `;`, and the line holds no `=`: exactly the WHEN of the requirement. A line with leading spaces, `p;x`, `pa ;x`, `w ;x` and `p x ;y` return nil and pass as typed.
- verify: The property test any_line_without_an_equals_sign_on_evennia computes its expected lines with an independent Rust model, not with the code under test, and covers the command-word and spacing cases of the SHALL sentence (p, page, P against w, pa, pose; tabs; no space).
- verify: The new evennia name patterns take an optional comma before the receiver list: From afar(?:,? \\([^)]*\\))?, . Both new lines of mush_pages_of_evennia fail with the older pattern, because its name class refuses '(' after 'From afar, '. So the test is no masked check.
- verify: The rule branch To \\([^)]*\\) you paged: ' is the only branch that takes 'To (Bob, Carol) you paged: 'hi''. The line of pages_of_evennia fails without it.
- verify: D2 says that the rule does not change. The From afar branch of the evennia rule is unchanged at head, and its From afar,  prefix takes the line From afar, (To Aria and Carol), Bob pages: hi. That line of pages_of_evennia guards the result, as task 1.2 states.
- verify: The verification run of cargo nextest run -p mu-cli --test world_config --locked exited 0.
- verify: Prior rows R-1, R-3 and R-5 are not raised again. The rule edit for D2 is gone from design.md and the code, and design.md Not covered lists the one-receiver sent form.

## Ledger

| id | first | last | severity | scope | consequence | location | disposition | basis | fixed_after | override | judge | claim |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| R-1 | 1 | 2 | should-fix | in-change | false-test | ["artifact",["tasks.md","1. The page script and patterns of Evennia"],"Make sure that each new line fails before the file changes."] | resolved | resolved in round 2 from fixed e7ae80a58f2d685524b3c834cde843fd54111034 | 1 |  |  | The rule line that task 1.2 adds for D2 is already accepted by the current rule `mux-page`, whose `From afar, ` branch is a prefix of `From afar, (…), `. The line passes at head, so the fail-first step of task 1.2 cannot hold for it. It also passes when the D2 edit of the rule is left out or broken. No line can tell the D2 edit of the rule apart from the current rule. |
| R-2 | 1 | 2 | should-fix | in-change | drift | ["artifact",["design.md","D1: The script reads the form itself"],"whose command word is `p` or `page` in any case, whose argument starts with `;` and holds no `=`"] | resolved | resolved in round 2 from fixed e7ae80a58f2d685524b3c834cde843fd54111034 | 1 |  |  | D1 has the Evennia page script test the command word p or page itself, a second copy of the split that mux.page already does in @mu/mux. |
| R-3 | 1 | 2 | suggestion | in-change |  | ["artifact",["design.md","D2: A comma after `afar` is optional"],"The two name patterns and the rule take `From afar(?:,? \\\\([^)]*\\\\))?, `."] | resolved | resolved in round 2 from fixed e7ae80a58f2d685524b3c834cde843fd54111034 | 1 |  | severity? should-fix 0.69 | D2 changes the rule mux-page for From afar, (...), but the rule at head already takes that line through its From afar, prefix; no requirement needs the rule edit, and task 1.2 cannot see the new pages_of_evennia line fail first. |
| R-4 | 1 | 2 | suggestion | in-change |  | ["artifact",["specs/mux-commands/spec.md","Requirement: Evennia gets a pose to the last accounts paged"],"Each other line that `mux.page` does not read SHALL pass as typed."] | resolved | resolved in round 2 from fixed e7ae80a58f2d685524b3c834cde843fd54111034 | 1 |  | severity? should-fix 0.65 | The requirement says that every other line passes as typed. That clause covers an unbounded set of strings. The planned test, and the existing `other_lines_on_each_type`, check fixed lists of lines. A D1 match that is too broad, such as one with no command-word check or one that ignores `=`, would pass on any line the lists do not hold. |
| R-5 | 1 | 2 | suggestion | in-change |  | ["artifact",["design.md","D3: One more branch for the sent page"],"The rule takes `To \\\\([^)]*\\\\) you paged: '`."] | resolved | resolved in round 2 from fixed e7ae80a58f2d685524b3c834cde843fd54111034 | 1 |  |  | No scenario covers a sent page to one receiver with no parentheses, such as `To Bob you paged: 'hi'`, and `## Not covered` of design.md does not list it. D3 takes only `To \\([^)]*\\) you paged: '`, so that line keeps the stream `main` only. Only the proposal names the form, under Not in this change. |
| R-6 | 2 | 2 | should-fix | in-change | unmet-requirement | ["artifact",["review","not-run"],"The commands on TinyMUX"] |  |  |  |  |  | covered row 'The commands on TinyMUX' has no verification run |
| R-7 | 2 | 2 | should-fix | in-change | unmet-requirement | ["artifact",["review","not-run"],"The commands on AresMUSH"] |  |  |  |  |  | covered row 'The commands on AresMUSH' has no verification run |
| R-8 | 2 | 2 | should-fix | in-change | unmet-requirement | ["artifact",["review","not-run"],"The commands on Evennia"] |  |  |  |  |  | covered row 'The commands on Evennia' has no verification run |
| R-9 | 2 | 2 | should-fix | in-change | unmet-requirement | ["artifact",["review","not-run"],"A pose with no space and no name on Evennia"] |  |  |  |  |  | covered row 'A pose with no space and no name on Evennia' has no verification run |
| R-10 | 2 | 2 | should-fix | in-change | unmet-requirement | ["artifact",["review","not-run"],"Lines of Evennia"] |  |  |  |  |  | covered row 'Lines of Evennia' has no verification run |
| R-11 | 2 | 2 | should-fix | in-change | unmet-requirement | ["artifact",["review","not-run"],"Pages of Evennia in a MUSH form"] |  |  |  |  |  | covered row 'Pages of Evennia in a MUSH form' has no verification run |
| R-12 | 2 | 2 | should-fix | in-change | unmet-requirement | ["artifact",["review","not-run"],"Sent pages of Evennia in a MUSH form"] |  |  |  |  |  | covered row 'Sent pages of Evennia in a MUSH form' has no verification run |
| R-13 | 2 | 2 | should-fix | in-change | unmet-requirement | ["artifact",["review","not-run"],"Lines of AresMUSH"] |  |  |  |  |  | covered row 'Lines of AresMUSH' has no verification run |
| R-14 | 2 | 2 | should-fix | in-change | unmet-requirement | ["artifact",["review","not-run"],"Pages of TinyMUX"] |  |  |  |  |  | covered row 'Pages of TinyMUX' has no verification run |
| R-15 | 2 | 2 | should-fix | in-change | unmet-requirement | ["artifact",["review","not-run"],"Pages of PennMUSH"] |  |  |  |  |  | covered row 'Pages of PennMUSH' has no verification run |
| R-16 | 2 | 2 | should-fix | in-change | unmet-requirement | ["artifact",["review","not-run"],"Pages of RhostMUSH"] |  |  |  |  |  | covered row 'Pages of RhostMUSH' has no verification run |
| R-17 | 2 | 2 | should-fix | in-change | unmet-requirement | ["artifact",["review","not-run"],"Pages of Evennia"] |  |  |  |  |  | covered row 'Pages of Evennia' has no verification run |
| R-18 | 2 | 2 | should-fix | in-change | unmet-requirement | ["artifact",["review","not-run"],"Pages of AresMUSH"] |  |  |  |  |  | covered row 'Pages of AresMUSH' has no verification run |
| R-19 | 2 | 2 | should-fix | in-change | unmet-requirement | ["artifact",["review","not-run"],"Lines that are not pages"] |  |  |  |  |  | covered row 'Lines that are not pages' has no verification run |
| R-20 | 2 | 2 | should-fix | in-change | unmet-requirement | ["artifact",["review","not-run"],"Lines that are not pages on the other servers"] |  |  |  |  |  | covered row 'Lines that are not pages on the other servers' has no verification run |
| R-21 | 2 | 2 | should-fix | in-change | unmet-requirement | ["artifact",["review","not-run"],"Lines that are not pages on RhostMUSH"] |  |  |  |  |  | covered row 'Lines that are not pages on RhostMUSH' has no verification run |
| R-22 | 2 | 2 | should-fix | in-change | unmet-requirement | ["artifact",["review","not-run"],"Lines that are not pages on Evennia"] |  |  |  |  |  | covered row 'Lines that are not pages on Evennia' has no verification run |
| R-23 | 2 | 2 | should-fix | in-change | unmet-requirement | ["artifact",["review","not-run"],"Lines that are not pages on AresMUSH"] |  |  |  |  |  | covered row 'Lines that are not pages on AresMUSH' has no verification run |

## Reviewed files

| path | content |
|---|---|
| crates/mu-cli/tests/world_config.rs | 877408853122b812299be8dca584a96bacbf138f |
| crates/mu-cli/tests/world_input.rs | ee3ae62bb4f7b9763eea04de46a1c23f073090c5 |
| crates/mu-core/src/world/types/evennia.toml | 326e8515a9ad80a0d9f39a90f23a78d2d425bb7f |
| crates/mu-core/src/world/types/evennia/mux-page.lua | 250a3ed2e8ead8ecbf04e318f84c84c6157172ce |
| crates/mu-server/tests/live_games.rs | cb9ee39b4ac876b5dc86bf60cd341180b9352d47 |
| docs/src/content/docs/guides/configuration.md | e7a5ba40088b6aac037a9414af6146163a6eca01 |
| openspec/changes/evennia-page-forms/.openspec.yaml | f74c6eb79926aecd5d52b7c5a7660b41cd0ec55c |
| openspec/changes/evennia-page-forms/clarify.md | c3828e2cc57e7e029acc58512bbbd7dafec03399 |
| openspec/changes/evennia-page-forms/design.md | 63a938b56ccc2b64fd1f30691bccdf2392192265 |
| openspec/changes/evennia-page-forms/proposal.md | b67ba195e5ed9aaf98d3f37cb771f686ef7c9a31 |
| openspec/changes/evennia-page-forms/specs/live-games/spec.md | 119942ef1c8d85b0c463f6aa19b62ed9ac41e300 |
| openspec/changes/evennia-page-forms/specs/mux-commands/spec.md | a676616f4528ef66f77de99c11f133fb124a12f2 |
| openspec/changes/evennia-page-forms/specs/world-config/spec.md | 94028c912ea970ee98b655e1cf17169db4b2a986 |
| openspec/changes/evennia-page-forms/tasks.md | sha256:b05b37edc7db1250bc5a2b38ea0a700b8ba299792f6dcc7dcb95d26cd3747073 |
| openspec/review.json | absent |

## Plan review (2026-12-13)

Verdict approve-with-notes at head 9047e6622bd3a5602a134d4209cdd0f3b53ef66f.

### Findings

| id | lens | severity | scope | claim | evidence | action | mark | judge | consequence |
|---|---|---|---|---|---|---|---|---|---|
| R-1 | plan-edges | should-fix | in-change | The rule line that task 1.2 adds for D2 is already accepted by the current rule `mux-page`, whose `From afar, ` branch is a prefix of `From afar, (…), `. The line passes at head, so the fail-first step of task 1.2 cannot hold for it. It also passes when the D2 edit of the rule is left out or broken. No line can tell the D2 edit of the rule apart from the current rule. | tasks.md > 1. The page script and patterns of Evennia — "Make sure that each new line fails before the file changes." | Limit D2 to the two name patterns in crates/mu-core/src/world/types/evennia.toml (lines 13 and 14), and leave the rule at line 20 as it is. In task 1.2, mark the line `From afar, (To Aria and Carol), Bob pages: hi` in `pages_of_evennia` as a guard that already passes at head. The fail-first step then applies only to the two new lines in `mush_pages_of_evennia` and to `To (Bob, Carol) you paged: 'hi'` in `pages_of_evennia`. |  |  | false-test |
| R-2 | plan-fit | should-fix | in-change | D1 has the Evennia page script test the command word p or page itself, a second copy of the split that mux.page already does in @mu/mux. | design.md > D1: The script reads the form itself — "whose command word is `p` or `page` in any case, whose argument starts with `;` and holds no `=`" | In D1, reuse mux.page with no module change: when mux.page(line) is nil, call it on string.gsub(line, "%s+", " x=", 1) (x is a placeholder name) and, if the mark is ";", return "page :" .. text. |  |  | drift |
| R-3 | plan-approach | suggestion | in-change | D2 changes the rule mux-page for From afar, (...), but the rule at head already takes that line through its From afar, prefix; no requirement needs the rule edit, and task 1.2 cannot see the new pages_of_evennia line fail first. | design.md > D2: A comma after `afar` is optional — "The two name patterns and the rule take `From afar(?:,? \\([^)]*\\))?, `." | Limit D2 and the second What Changes item to the two name patterns, and say in task 1.2 that the line From afar, (To Aria and Carol), Bob pages: hi already passes in pages_of_evennia. |  | severity? should-fix 0.69 |  |
| R-4 | plan-edges | suggestion | in-change | The requirement says that every other line passes as typed. That clause covers an unbounded set of strings. The planned test, and the existing `other_lines_on_each_type`, check fixed lists of lines. A D1 match that is too broad, such as one with no command-word check or one that ignores `=`, would pass on any line the lists do not hold. | specs/mux-commands/spec.md > Requirement: Evennia gets a pose to the last accounts paged — "Each other line that `mux.page` does not read SHALL pass as typed." | Add a proptest (already a dev-dependency of mu-cli) in crates/mu-cli/tests/world_input.rs, as crates/mu-core/src/framer.rs does. It generates a vector of lines from `(p\|page\|P\|w\|pa)` + spaces + `[;:=a-z ']{0,12}`, sends them in one `lines_of(&of_type("evennia"), …)` run, and checks this oracle: a line with no `=` whose word is p or page and whose argument starts with `;` gives `page :` and the rest. Any other line without `=` comes back unchanged. Verify with `cargo nextest run -p mu-cli --test world_input --locked`. |  | severity? should-fix 0.65 |  |
| R-5 | plan-edges | suggestion | in-change | No scenario covers a sent page to one receiver with no parentheses, such as `To Bob you paged: 'hi'`, and `## Not covered` of design.md does not list it. D3 takes only `To \\([^)]*\\) you paged: '`, so that line keeps the stream `main` only. Only the proposal names the form, under Not in this change. | design.md > D3: One more branch for the sent page — "The rule takes `To \\([^)]*\\) you paged: '`." | Add the sent form `To NAME you paged: '…'` with one receiver and no parentheses to `## Not covered` of design.md. |  |  |  |

### Coverage matrix

| scenario | covered by | status | verified | added |
|---|---|---|---|---|

### Not run

Plan phase: no verification runs.
