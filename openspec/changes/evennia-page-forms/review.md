---
verdict: approve
phase: implementation
reviewed_at: 2026-12-13T18:44:55+00:00
head: bd58621b4319684355466b68c49f31a52b5dd1eb
round: 4
next_id: 25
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

## Repeats

None.

## Accepted

None.

## Rounds

| round | phase | kind | head | digest | specs | verdict | new | repeats | regressions | resolved | decision |
|---|---|---|---|---|---|---|---|---|---|---|---|
| 1 | plan | pass | 9047e6622bd3a5602a134d4209cdd0f3b53ef66f | 708dfb8c9d80fbccfd8293495977e77dda307f8ef872f504d6c735c8d7ed91b4 | 83a799f812ac | approve-with-notes | 5 | 0 | 0 | 0 |  |
| 2 | implementation | pass | 1c05739958214cc89547057b592abf41ec5e16f5 | 6fad190f920886a293263ed10803083382b8754f33bcb296e249b8def519cada | 83a799f812ac | approve-with-notes | 1 | 0 | 0 | 0 |  |
| 3 | implementation | pass | e6331360e9fec482d3b07d42fd3ea1829e459e1f | 0780191d2d33bfe204117b3123d329dc79257393b98e4865582451e84896dde3 | e98e716b282b | approve-with-notes | 1 | 0 | 0 | 5 |  |
| 4 | implementation | pass | bd58621b4319684355466b68c49f31a52b5dd1eb | 7d6c437541ba278dfdc62f09f38b508678a60d07233d35a2ed6e382a25912293 | e98e716b282b | approve | 0 | 0 | 0 | 1 |  |

## Judge

judge: 0 questions, 0.000 USD

## Requirements

| requirement | grade | evidence | reason | round |
|---|---|---|---|---|
| The commands in their TinyMUX form reach each live game | MET | crates/mu-core/src/world/types/evennia/mux-page.lua:7 — "local page = mux.page((string.gsub(line, "%s+", " x=", 1)))"; crates/mu-core/src/world/types/evennia/mux-page.lua:9 — "return "page :" .. page.text"; crates/mu-server/tests/live_games.rs:216 — "line: "p ;'s mux-page-10","; crates/mu-server/tests/live_games.rs:217 — "shows: "admin 's mux-page-10","; crates/mu-server/tests/live_games.rs:368 — "event.kind == EventKind::Line && text.contains(shows) && !text.contains(line)"; crates/mu-server/tests/live_games.rs:168 — "shows: "You can't PM just yourself.","; crates/mu-server/tests/live_games.rs:131 — "("p wizard=:mux-page-4", "mux-page-4")," |  | 4 |
| Evennia gets a pose to the last accounts paged | MET | crates/mu-core/src/world/types/evennia/mux-page.lua:7 — "local page = mux.page((string.gsub(line, "%s+", " x=", 1)))"; crates/mu-core/src/world/types/evennia/mux-page.lua:9 — "return "page :" .. page.text"; crates/mu-core/src/world/types/evennia/mux-page.lua:17 — "return pose_to_the_last(line)"; crates/mu-cli/tests/world_input.rs:874 — "lines_of(&of_type("evennia"), &lines),"; crates/mu-cli/tests/world_input.rs:880 — ""page ;'s,a = b","; crates/mu-cli/tests/world_input.rs:911 — ".and_then(\|(_, argument)\| argument.trim_start().strip_prefix(';'))"; crates/mu-cli/tests/world_input.rs:916 — "prop_assert_eq!(lines_of(&of_type("evennia"), &given), expected);" |  | 4 |
| A line that is not a clear form passes each type | MET | crates/mu-core/src/world/types/evennia/mux-page.lua:11 — "return nil"; crates/mu-core/src/lua/mux.lua:41 — "local word, rest = string.match(line, "^(%a+)%s+(.*)$")"; crates/mu-cli/tests/world_input.rs:961 — "assert_eq!(lines_of(&of_type(name), &lines), lines, "{name}");"; crates/mu-cli/tests/world_input.rs:994 — "assert_eq!(lines[0], long, "{name}");"; crates/mu-cli/tests/world_input.rs:57 — "assert_eq!((status, errors), (Some(0), Vec::new()));" |  | 4 |
| The patterns of Evennia and AresMUSH find a sender | MET | crates/mu-core/src/world/types/evennia.toml:13 — "'''^From afar(?:,? \\([^)]*\\))?, ([^,:="()\\[\\]“”]+?) pages: ''',"; crates/mu-core/src/world/types/evennia.toml:14 — "'''^From afar(?:,? \\([^)]*\\))?, (?:to [^:]+: )?([^\\s,:="()\\[\\]“”]+?)(?:'s)?(?=[\\s,.!?;:]\|$)''',"; crates/mu-core/src/world/types/aresmush.toml:12 — "'''^<PM> \\(to [^)]*\\) ([^\\s,:="()\\[\\]“”]+?)(?:'s)?(?=[\\s,.!?;:]\|$)''',"; crates/mu-cli/tests/world_config.rs:3405 — "("From afar, (To Aria and Carol), Jo Ann pages: hi", "Jo Ann"),"; crates/mu-cli/tests/world_config.rs:3418 — "("To (Bob, Carol) you paged: 'hi'", ""),"; crates/mu-cli/tests/world_config.rs:3309 — "assert_eq!(text.lines().collect::<Vec<_>>(), expected);" |  | 4 |
| A default rule finds each page | MET | crates/mu-core/src/world/types/evennia.toml:21 — "\|You paged [^:]+? with: '\|To \\([^)]*\\) you paged: '\|Long distance to [^:]+: )'''"; crates/mu-core/src/world/types/tinymux.toml:19 — "\|From afar, \|You paged [^:]+? with [‘']\|Long distance to [^:]+: \|You page [^:"]+\\.$)'''"; crates/mu-cli/tests/world_config.rs:3016 — "("To (Bob, Carol) you paged: 'hi'", "pages,main"),"; crates/mu-cli/tests/world_config.rs:3080 — "("To (Bob) you bow.", "main"),"; crates/mu-cli/tests/world_config.rs:2858 — "assert_eq!(first_fields(&match_lines(&config, &texts)), expected);" |  | 4 |

## Coverage matrix

| scenario | covered by | status | verified | added |
|---|---|---|---|---|
| The commands on TinyMUX | crates/mu-server/tests/live_games.rs: tinymux | covered | pass | 4 |
| The commands on AresMUSH | crates/mu-server/tests/live_games.rs: aresmush | covered | pass | 4 |
| The commands on Evennia | crates/mu-server/tests/live_games.rs: evennia | covered | pass | 4 |
| A pose with no space and no name on Evennia | crates/mu-cli/tests/world_input.rs: pages_with_a_pose_and_no_name_on_evennia | covered | pass | 4 |
| Other lines on each type | crates/mu-cli/tests/world_input.rs: other_lines_on_each_type | covered | pass | 4 |
| A long line on each type | crates/mu-cli/tests/world_input.rs: a_long_line_on_each_type | covered | pass | 4 |
| Lines of Evennia | crates/mu-cli/tests/world_config.rs: names_of_evennia | covered | pass | 4 |
| Pages of Evennia in a MUSH form | crates/mu-cli/tests/world_config.rs: mush_pages_of_evennia | covered | pass | 4 |
| Sent pages of Evennia in a MUSH form | crates/mu-cli/tests/world_config.rs: sent_mush_pages_of_evennia | covered | pass | 4 |
| Lines of AresMUSH | crates/mu-cli/tests/world_config.rs: names_of_aresmush | covered | pass | 4 |
| Pages of TinyMUX | crates/mu-cli/tests/world_config.rs: pages_of_tinymux | covered | pass | 4 |
| Pages of PennMUSH | crates/mu-cli/tests/world_config.rs: pages_of_pennmush | covered | pass | 4 |
| Pages of RhostMUSH | crates/mu-cli/tests/world_config.rs: pages_of_rhostmush | covered | pass | 4 |
| Pages of Evennia | crates/mu-cli/tests/world_config.rs: pages_of_evennia | covered | pass | 4 |
| Pages of AresMUSH | crates/mu-cli/tests/world_config.rs: pages_of_aresmush | covered | pass | 4 |
| Lines that are not pages | crates/mu-cli/tests/world_config.rs: lines_that_are_not_pages | covered | pass | 4 |
| Lines that are not pages on the other servers | crates/mu-cli/tests/world_config.rs: lines_that_are_not_pages_on_the_other_servers | covered | pass | 4 |
| Lines that are not pages on RhostMUSH | crates/mu-cli/tests/world_config.rs: lines_that_are_not_pages_on_rhostmush | covered | pass | 4 |
| Lines that are not pages on Evennia | crates/mu-cli/tests/world_config.rs: lines_that_are_not_pages_on_evennia | covered | pass | 4 |
| Lines that are not pages on AresMUSH | crates/mu-cli/tests/world_config.rs: lines_that_are_not_pages_on_aresmush | covered | pass | 4 |

### Not run

None.

## Verification runs

- exit 0: `cargo nextest run -p mu-cli --test world_input --locked`
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked`
- exit 0: `mise run test:games`
- exit 0: `mise run docs:check`
- exit 0: `mise run check`
- exit 0: `cargo nextest run -p mu-server --test live_games --locked --run-ignored only --profile games -E 'test(=tinymux)'`
- exit 0: `cargo nextest run -p mu-server --test live_games --locked --run-ignored only --profile games -E 'test(=aresmush)'`
- exit 0: `cargo nextest run -p mu-server --test live_games --locked --run-ignored only --profile games -E 'test(=evennia)'`
- exit 0: `cargo nextest run -p mu-cli --test world_input --locked -E 'test(=pages_with_a_pose_and_no_name_on_evennia)'`
- exit 0: `cargo nextest run -p mu-cli --test world_input --locked -E 'test(=other_lines_on_each_type)'`
- exit 0: `cargo nextest run -p mu-cli --test world_input --locked -E 'test(=any_line_without_an_equals_sign_on_evennia)'`
- exit 0: `cargo nextest run -p mu-cli --test world_input --locked -E 'test(=a_long_line_on_each_type)'`
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(=names_of_evennia)'`
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(=mush_pages_of_evennia)'`
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(=sent_mush_pages_of_evennia)'`
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(=names_of_aresmush)'`
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(=pages_of_tinymux)'`
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(=pages_of_pennmush)'`
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(=pages_of_rhostmush)'`
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(=pages_of_evennia)'`
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(=pages_of_aresmush)'`
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(=lines_that_are_not_pages)'`
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(=lines_that_are_not_pages_on_the_other_servers)'`
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(=lines_that_are_not_pages_on_rhostmush)'`
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(=lines_that_are_not_pages_on_evennia)'`
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(=lines_that_are_not_pages_on_aresmush)'`

## Dropped

None.

## Lens notes

- verify: All five tasks of apply.json are done, so no open-task finding.
- verify: The new Evennia command `p ;'s mux-page-10` follows `p admin=;'s mux-page-5` in the same list, so the last account paged is admin when it runs. The game answers lines of one connection in order, and the wait on the mux-page-5 answer comes first, so the wait for the sixth text names no race.
- verify: The sixth text fails without the D1 rewrite: the old script passes `p ;'s mux-page-10` as typed, and Evennia has no command `p`, so no line holds `admin 's mux-page-10` (with the space of a page pose) without also holding the line as sent.
- verify: page_streams also asserts the streams pages and main for each line with `mux-page-10`, so the new page lines pass through the rule of the type on the live game.
- verify: Verification runs 3 and 8 (mise run test:games, and the evennia live test with --run-ignored only) exited 0.
- verify: Row R-24 (fixed, crates/mu-cli/tests/world_input.rs:895) belongs to the requirement of another batch and is not checked here.
- verify: R-24 (fixed): the oracle of any_line_without_an_equals_sign_on_evennia now reads the command word from the joined line with split_once on a space or a tab, so word `pa` with rest `ge ;x` expects `page :x`, as the script gives. The defect is gone.
- verify: pose_to_the_last replaces the first run of spaces with ` x=`. directed only matches when that run follows the command word, so the rewrite fires only for `p`/`page` with spaces and a rest that starts with `;`. A rest with `=` and a `;` start always gives mux.page a name, so the original line is read before the rewrite is tried.
- verify: The added gsub and second mux.page call are each linear in the length of the line, so the any-length clause holds for the long letter line and for long runs of spaces.
- verify: D2 and D3 (evennia.toml) are in place as designed. Their requirements belong to another batch and are not graded here.
- verify: The new lines of mush_pages_of_evennia with `From afar, (To Aria and Carol), ` are not masked: without the D2 group `,? \\(` both name patterns fail on `(`, which their name classes exclude, so the line gets no name. With D2 in the pose pattern alone, line 8 would give `Jo`, not `Jo Ann`, so the test also pins the D2 edit of the `pages: ` pattern.
- verify: The new line `To (Bob, Carol) you paged: 'hi'` of pages_of_evennia is not masked: no other branch of the rule mux-page of evennia takes a line that starts with `To (`.
- verify: D2 and D3 hold at head: evennia.toml lines 13 and 14 take `From afar(?:,? \\([^)]*\\))?, `, and the rule at line 21 keeps `From afar(?: \\([^)]*\\))?, ` and adds the branch `To \\([^)]*\\) you paged: '`.
- verify: unlisted-edge: a pose page in the MUSH form from a sender whose name has a space, such as `From afar, Jo Ann waves`, gives the name `Jo` through evennia.toml line 14. The line is ambiguous (it can be `Jo` posing `Ann waves`), the same holds for tinymux before this change, and no scenario or `Not covered` entry states it.
- verify: The rules of tinymux, pennmush, rhostmush and aresmush do not change in this change. Their scenarios are graded on the unchanged toml files and the passing tests, which assert the exact first field of every line.

## Ledger

| id | first | last | severity | scope | consequence | location | disposition | basis | fixed_after | override | judge | claim |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| R-1 | 1 | 3 | should-fix | in-change | false-test | ["artifact",["tasks.md","1. The page script and patterns of Evennia"],"Make sure that each new line fails before the file changes."] | resolved | resolved in round 3 from fixed e7ae80a58f2d685524b3c834cde843fd54111034 | 1 |  |  | The rule line that task 1.2 adds for D2 is already accepted by the current rule `mux-page`, whose `From afar, ` branch is a prefix of `From afar, (…), `. The line passes at head, so the fail-first step of task 1.2 cannot hold for it. It also passes when the D2 edit of the rule is left out or broken. No line can tell the D2 edit of the rule apart from the current rule. |
| R-2 | 1 | 3 | should-fix | in-change | drift | ["artifact",["design.md","D1: The script reads the form itself"],"whose command word is `p` or `page` in any case, whose argument starts with `;` and holds no `=`"] | resolved | resolved in round 3 from fixed e7ae80a58f2d685524b3c834cde843fd54111034 | 1 |  |  | D1 has the Evennia page script test the command word p or page itself, a second copy of the split that mux.page already does in @mu/mux. |
| R-3 | 1 | 3 | suggestion | in-change |  | ["artifact",["design.md","D2: A comma after `afar` is optional"],"The two name patterns and the rule take `From afar(?:,? \\\\([^)]*\\\\))?, `."] | resolved | resolved in round 3 from fixed e7ae80a58f2d685524b3c834cde843fd54111034 | 1 |  | severity? should-fix 0.69 | D2 changes the rule mux-page for From afar, (...), but the rule at head already takes that line through its From afar, prefix; no requirement needs the rule edit, and task 1.2 cannot see the new pages_of_evennia line fail first. |
| R-4 | 1 | 3 | suggestion | in-change |  | ["artifact",["specs/mux-commands/spec.md","Requirement: Evennia gets a pose to the last accounts paged"],"Each other line that `mux.page` does not read SHALL pass as typed."] | resolved | resolved in round 3 from fixed e7ae80a58f2d685524b3c834cde843fd54111034 | 1 |  | severity? should-fix 0.65 | The requirement says that every other line passes as typed. That clause covers an unbounded set of strings. The planned test, and the existing `other_lines_on_each_type`, check fixed lists of lines. A D1 match that is too broad, such as one with no command-word check or one that ignores `=`, would pass on any line the lists do not hold. |
| R-5 | 1 | 3 | suggestion | in-change |  | ["artifact",["design.md","D3: One more branch for the sent page"],"The rule takes `To \\\\([^)]*\\\\) you paged: '`."] | resolved | resolved in round 3 from fixed e7ae80a58f2d685524b3c834cde843fd54111034 | 1 |  |  | No scenario covers a sent page to one receiver with no parentheses, such as `To Bob you paged: 'hi'`, and `## Not covered` of design.md does not list it. D3 takes only `To \\([^)]*\\) you paged: '`, so that line keeps the stream `main` only. Only the proposal names the form, under Not in this change. |
| R-6 | 2 | 2 | should-fix | in-change | unmet-requirement | ["artifact",["review","not-run"],"The commands on TinyMUX"] | refuted | The run exists: cargo nextest of the test tinymux in live_games exited 0 at the reviewed head. The covered_by cell held nested parentheses that the matcher does not read. |  |  |  | covered row 'The commands on TinyMUX' has no verification run |
| R-24 | 3 | 4 | should-fix | in-change | false-test | ["path","crates/mu-cli/tests/world_input.rs",895] | resolved | resolved in round 4 from fixed 9e42ad57cd83495232683f10712a35077a7d0c20 | 3 |  |  | The oracle of the property test any_line_without_an_equals_sign_on_evennia takes the command word from the generated part `word`, but the code reads it from the joined line. With `space` empty, `rest` can carry on the word: word `pa` with rest `ge ;x` gives the line `page ;x`, and word `P` with rest `age ;x` gives `Page ;x`. The script correctly rewrites each as `page :x`, as the requirement says, but the oracle expects the line unchanged, so the test fails with correct code. Proptest takes a random seed here (no PROPTEST seed set in the repository), so the test can fail at random, about once in ten thousand runs by the sizes of its strategies. |

## Reviewed files

| path | content |
|---|---|
| crates/mu-cli/tests/world_config.rs | 4e6a5d7f8cfcd19a9b0ab54f2d3a723a23b765aa |
| crates/mu-cli/tests/world_input.rs | 5368a646df0c9baf45d53a6191d111cc092d2981 |
| crates/mu-core/src/world/types/evennia.toml | 326e8515a9ad80a0d9f39a90f23a78d2d425bb7f |
| crates/mu-core/src/world/types/evennia/mux-page.lua | 36ffc5b8be671d5a34b9e0a387805bd02c2ccefd |
| crates/mu-server/tests/live_games.rs | cb9ee39b4ac876b5dc86bf60cd341180b9352d47 |
| docs/src/content/docs/guides/configuration.md | a515106a13ee4beddc2dcfff49ecae52b2a1b779 |
| openspec/changes/evennia-page-forms/.openspec.yaml | f74c6eb79926aecd5d52b7c5a7660b41cd0ec55c |
| openspec/changes/evennia-page-forms/clarify.md | c3828e2cc57e7e029acc58512bbbd7dafec03399 |
| openspec/changes/evennia-page-forms/design.md | 7798db79427c519e5749447f68d155622878348b |
| openspec/changes/evennia-page-forms/proposal.md | b67ba195e5ed9aaf98d3f37cb771f686ef7c9a31 |
| openspec/changes/evennia-page-forms/specs/live-games/spec.md | 119942ef1c8d85b0c463f6aa19b62ed9ac41e300 |
| openspec/changes/evennia-page-forms/specs/mux-commands/spec.md | 047fe01b0675d72e6a8f3efcfcb250f6eb4d398e |
| openspec/changes/evennia-page-forms/specs/world-config/spec.md | a1e895c27a860590209ac19d46c03ee5b02334df |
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
