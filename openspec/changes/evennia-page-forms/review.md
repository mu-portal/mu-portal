---
verdict: approve-with-notes
phase: plan
reviewed_at: 2026-12-13T17:38:08+00:00
head: 9047e6622bd3a5602a134d4209cdd0f3b53ef66f
round: 1
next_id: 6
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

None.

## Intent

| item | source | requirements |
|---|---|---|
| Fix GitHub issue #492, gap 1: mu world input passes p ;'s here unchanged, so the game shows the ; | goal | Evennia gets a pose to the last accounts paged; The commands in their TinyMUX form reach each live game |
| Fix GitHub issue #492, gap 2: mu world match --names reads no name from From afar, (To Ann and Bob), Cara pages: hi | goal | The patterns of Evennia and AresMUSH find a sender |
| Fix GitHub issue #492, gap 3: mu world match gives To (Ann, Bob) you paged: 'hi' the stream main only | goal | A default rule finds each page |
| The script `mux-page` of `evennia` sends `p ;text` and `page ;text`, with no `=`, as `page :text`. | what-changes | Evennia gets a pose to the last accounts paged; The commands in their TinyMUX form reach each live game |
| The name patterns and the rule `mux-page` of `evennia` also take `From afar, (…), `, with a comma after `afar`. | what-changes | The patterns of Evennia and AresMUSH find a sender; A default rule finds each page |
| The rule `mux-page` of `evennia` also takes the sent page `To (…) you paged: '…'`. | what-changes | A default rule finds each page; The patterns of Evennia and AresMUSH find a sender |

## Findings

| id | lens | severity | scope | claim | evidence | action | mark | judge | consequence |
|---|---|---|---|---|---|---|---|---|---|
| R-1 | plan-edges | should-fix | in-change | The rule line that task 1.2 adds for D2 is already accepted by the current rule `mux-page`, whose `From afar, ` branch is a prefix of `From afar, (…), `. The line passes at head, so the fail-first step of task 1.2 cannot hold for it. It also passes when the D2 edit of the rule is left out or broken. No line can tell the D2 edit of the rule apart from the current rule. | tasks.md > 1. The page script and patterns of Evennia — "Make sure that each new line fails before the file changes." | Limit D2 to the two name patterns in crates/mu-core/src/world/types/evennia.toml (lines 13 and 14), and leave the rule at line 20 as it is. In task 1.2, mark the line `From afar, (To Aria and Carol), Bob pages: hi` in `pages_of_evennia` as a guard that already passes at head. The fail-first step then applies only to the two new lines in `mush_pages_of_evennia` and to `To (Bob, Carol) you paged: 'hi'` in `pages_of_evennia`. |  |  | false-test |
| R-2 | plan-fit | should-fix | in-change | D1 has the Evennia page script test the command word p or page itself, a second copy of the split that mux.page already does in @mu/mux. | design.md > D1: The script reads the form itself — "whose command word is `p` or `page` in any case, whose argument starts with `;` and holds no `=`" | In D1, reuse mux.page with no module change: when mux.page(line) is nil, call it on string.gsub(line, "%s+", " x=", 1) (x is a placeholder name) and, if the mark is ";", return "page :" .. text. |  |  | drift |
| R-3 | plan-approach | suggestion | in-change | D2 changes the rule mux-page for From afar, (...), but the rule at head already takes that line through its From afar, prefix; no requirement needs the rule edit, and task 1.2 cannot see the new pages_of_evennia line fail first. | design.md > D2: A comma after `afar` is optional — "The two name patterns and the rule take `From afar(?:,? \\([^)]*\\))?, `." | Limit D2 and the second What Changes item to the two name patterns, and say in task 1.2 that the line From afar, (To Aria and Carol), Bob pages: hi already passes in pages_of_evennia. |  | severity? should-fix 0.69 |  |
| R-4 | plan-edges | suggestion | in-change | The requirement says that every other line passes as typed. That clause covers an unbounded set of strings. The planned test, and the existing `other_lines_on_each_type`, check fixed lists of lines. A D1 match that is too broad, such as one with no command-word check or one that ignores `=`, would pass on any line the lists do not hold. | specs/mux-commands/spec.md > Requirement: Evennia gets a pose to the last accounts paged — "Each other line that `mux.page` does not read SHALL pass as typed." | Add a proptest (already a dev-dependency of mu-cli) in crates/mu-cli/tests/world_input.rs, as crates/mu-core/src/framer.rs does. It generates a vector of lines from `(p\|page\|P\|w\|pa)` + spaces + `[;:=a-z ']{0,12}`, sends them in one `lines_of(&of_type("evennia"), …)` run, and checks this oracle: a line with no `=` whose word is p or page and whose argument starts with `;` gives `page :` and the rest. Any other line without `=` comes back unchanged. Verify with `cargo nextest run -p mu-cli --test world_input --locked`. |  | severity? should-fix 0.65 |  |
| R-5 | plan-edges | suggestion | in-change | No scenario covers a sent page to one receiver with no parentheses, such as `To Bob you paged: 'hi'`, and `## Not covered` of design.md does not list it. D3 takes only `To \\([^)]*\\) you paged: '`, so that line keeps the stream `main` only. Only the proposal names the form, under Not in this change. | design.md > D3: One more branch for the sent page — "The rule takes `To \\([^)]*\\) you paged: '`." | Add the sent form `To NAME you paged: '…'` with one receiver and no parentheses to `## Not covered` of design.md. |  |  |  |

## Repeats

None.

## Accepted

None.

## Rounds

| round | phase | kind | head | digest | specs | verdict | new | repeats | regressions | resolved | decision |
|---|---|---|---|---|---|---|---|---|---|---|---|
| 1 | plan | pass | 9047e6622bd3a5602a134d4209cdd0f3b53ef66f | 708dfb8c9d80fbccfd8293495977e77dda307f8ef872f504d6c735c8d7ed91b4 | 83a799f812ac | approve-with-notes | 5 | 0 | 0 | 0 |  |

## Judge

judge: 10 questions, 0.000 USD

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

- plan-approach: Task 1.2 also asks that the new line To (Bob, Carol) you paged: 'hi' of sent_mush_pages_of_evennia fail first. No name pattern at head names it, so that line passes before the change as well; it is a regression guard, not a red-first line.
- plan-approach: The working tree is not at head for crates/mu-server/tests/live_games.rs: an uncommitted edit adds the command page :'s mux-page-10. Task 1.3 asks for p ;'s mux-page-10, which goes through the script of D1; the uncommitted form bypasses it. The review judged head only.
- plan-approach: The design's facts about CmdPage of the pinned Evennia (evennia 6.1.0 in crates/mu-server/tests/games/evennia/Dockerfile) were not read: the package is not in the repository. Task 1.3 checks the pose to the last account paged against the live game. The empty pose of p ; is not checked live.
- plan-approach: Issue #492 was not read (no gh access in this agent). The goal is split into the three gaps as proposal.md Why states them.
- plan-approach: The intent map takes the three top bullets of What Changes as its items. The What you notice list under the same heading describes their effects and is carried by the same requirements.
- plan-approach: Checked by reading: mux.page returns nil with no = (crates/mu-core/src/lua/mux.lua line 46), so D1 sees p ;text; p ;'s a=b gives page ;'s,a = b through names_of; the D2 name patterns give Jo Ann and Bob on the From afar, (To ...), forms; the D3 branch matches To (Bob, Carol) you paged: 'hi' and no name pattern does.
- plan-edges: I1: A line that is `p` or `page` in any case, then spaces, then text that starts with `;` and holds no `=` becomes `page :` and the rest \| enforced at crates/mu-core/src/world/types/evennia/mux-page.lua (task 1.1) \| boundary test pages_with_a_pose_and_no_name_on_evennia: `p ;` (empty), `PAGE  ;s hat` (case, two spaces), `p ;'s a=b` (the `=` side), `p :waves` (other mark), `w ;'s hat` (other word).
- plan-edges: I2: Any other line that mux.page does not read passes as typed \| enforced at mux-page.lua returning nil \| boundary test `p :waves`, `w ;'s hat` (task 1.1) and the existing other_lines_on_each_type and pages_on_evennia (`p hi`, `p`) in crates/mu-cli/tests/world_input.rs. See ped-2 for the unbounded domain.
- plan-edges: I3: A line with `=` is read by mux.page before D1, so a pose to the last accounts paged never holds `=` \| enforced at mux.lua directed() (`=` check, crates/mu-core/src/lua/mux.lua:45) \| boundary test `p ;'s a=b` -> `page ;'s,a = b`. Probe at head gave that output.
- plan-edges: I4: A `From afar, (…), ` line yields its sender, by name pattern 2 for `pages:` and by name pattern 3 otherwise \| enforced at evennia.toml lines 13-14 (task 1.2) \| boundary test: the two new lines of mush_pages_of_evennia, which give no name at head (probed), plus the existing no-comma lines.
- plan-edges: I5: A `To (…) you paged: '` line gets pages,main and no name \| enforced at evennia.toml rule line 20 (task 1.2, D3) \| boundary test pages_of_evennia and sent_mush_pages_of_evennia. Probe at head: streams `main` and no name.
- plan-edges: I6: The live `p ;'s` page reaches the last account paged as a pose \| enforced at mux-page.lua and checked live in crates/mu-server/tests/live_games.rs commands() \| the check `text.contains(shows) && !text.contains(line)` with shows `admin 's mux-page-10` fails if the script does not rewrite: Evennia has no command `p`, per the comment in EVENNIA. It also fails for a wrong mark, which would give `pages: ;'s`. page_streams then needs pages,main on the echo `You paged admin with: '…'`, which the rule already takes.
- plan-edges: Probes: I ran target/debug/mu (built from the pre-change sources, since evennia.toml and mux-page.lua are unchanged at head) under probe/ in the handoff directory. `world match` gave `pages,main` for `From afar, (To Aria and Carol), Bob pages: hi` at head, which is the basis of ped-1. `world input` returned `p ;'s hat`, `PAGE  ;s hat` and `p ;` unchanged, so the task 1.1 test fails first as planned.
- plan-edges: In task 1.2, the new line `To (Bob, Carol) you paged: 'hi'` of sent_mush_pages_of_evennia expects no name, and it already gives no name at head. It is a guard and cannot fail first. The fail-first wording of task 1.2 should exclude it, as ped-1 asks for the rule line.
- plan-edges: design.md lists `## Invariants` as None, but the mux-commands requirement states a universal pass-as-typed clause (I2). Task 1.1 enforces and tests it, so it gets no unenforced finding.
- plan-edges: No weakened requirement: diffs of the two MODIFIED world-config requirements and the live-games requirement against openspec/specs add lines and scenario steps only.
- plan-edges: The working tree has an uncommitted edit of crates/mu-server/tests/live_games.rs that adds `page :'s mux-page-10`. I judged head, which does not hold it. Its line sends the rewritten form directly, so it would not prove task 1.3, which needs `p ;'s mux-page-10`.
- plan-fit: The working tree of crates/mu-server/tests/live_games.rs differs from head: line 216 already holds the command `page :'s mux-page-10`. Task 1.3 adds `p ;'s mux-page-10`, so that line is to be replaced, not added beside it.
- plan-fit: D2 edits the `From afar` prefix in the three places of evennia.toml that already hold it, and adds no new copy.

## Ledger

| id | first | last | severity | scope | consequence | location | disposition | basis | fixed_after | override | judge | claim |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| R-1 | 1 | 1 | should-fix | in-change | false-test | ["artifact",["tasks.md","1. The page script and patterns of Evennia"],"Make sure that each new line fails before the file changes."] | fixed | e7ae80a58f2d685524b3c834cde843fd54111034 | 1 |  |  | The rule line that task 1.2 adds for D2 is already accepted by the current rule `mux-page`, whose `From afar, ` branch is a prefix of `From afar, (…), `. The line passes at head, so the fail-first step of task 1.2 cannot hold for it. It also passes when the D2 edit of the rule is left out or broken. No line can tell the D2 edit of the rule apart from the current rule. |
| R-2 | 1 | 1 | should-fix | in-change | drift | ["artifact",["design.md","D1: The script reads the form itself"],"whose command word is `p` or `page` in any case, whose argument starts with `;` and holds no `=`"] | fixed | e7ae80a58f2d685524b3c834cde843fd54111034 | 1 |  |  | D1 has the Evennia page script test the command word p or page itself, a second copy of the split that mux.page already does in @mu/mux. |
| R-3 | 1 | 1 | suggestion | in-change |  | ["artifact",["design.md","D2: A comma after `afar` is optional"],"The two name patterns and the rule take `From afar(?:,? \\\\([^)]*\\\\))?, `."] | fixed | e7ae80a58f2d685524b3c834cde843fd54111034 | 1 |  | severity? should-fix 0.69 | D2 changes the rule mux-page for From afar, (...), but the rule at head already takes that line through its From afar, prefix; no requirement needs the rule edit, and task 1.2 cannot see the new pages_of_evennia line fail first. |
| R-4 | 1 | 1 | suggestion | in-change |  | ["artifact",["specs/mux-commands/spec.md","Requirement: Evennia gets a pose to the last accounts paged"],"Each other line that `mux.page` does not read SHALL pass as typed."] | fixed | e7ae80a58f2d685524b3c834cde843fd54111034 | 1 |  | severity? should-fix 0.65 | The requirement says that every other line passes as typed. That clause covers an unbounded set of strings. The planned test, and the existing `other_lines_on_each_type`, check fixed lists of lines. A D1 match that is too broad, such as one with no command-word check or one that ignores `=`, would pass on any line the lists do not hold. |
| R-5 | 1 | 1 | suggestion | in-change |  | ["artifact",["design.md","D3: One more branch for the sent page"],"The rule takes `To \\\\([^)]*\\\\) you paged: '`."] | fixed | e7ae80a58f2d685524b3c834cde843fd54111034 | 1 |  |  | No scenario covers a sent page to one receiver with no parentheses, such as `To Bob you paged: 'hi'`, and `## Not covered` of design.md does not list it. D3 takes only `To \\([^)]*\\) you paged: '`, so that line keeps the stream `main` only. Only the proposal names the form, under Not in this change. |
