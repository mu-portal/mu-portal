---
verdict: approve
phase: implementation
plan: skipped
reviewed_at: 2026-12-27T14:36:44+00:00
head: bfdbce324a1c906b1e5972f58e12cc3184288d1f
round: 2
next_id: 1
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
| 1 | plan | check | 7887427ce25700ab6c89cfedeaa8864070e6cc16 | 60a82b46d89cf981e7ca06c720f43c61ccf4cc3cf4f6ff00ae05d059b97912c3 | fe8dc406daac | approve | 0 | 0 | 0 | 0 |  |
| 2 | implementation | pass | bfdbce324a1c906b1e5972f58e12cc3184288d1f | eae54969817748f46db42f556cf84b0369fb7b014e338002007bec6186f92c44 | 8e016deef256 | approve | 0 | 0 | 0 | 0 |  |

## Judge

judge: 0 questions, 0.000 USD

## Requirements

| requirement | grade | evidence | reason | round |
|---|---|---|---|---|
| A step of a tab needs the shown tab | MET | crates/mu-model/src/commands.rs:494 — "let holds = self.layouts.has_id(focused, seen.layout)"; crates/mu-model/src/commands.rs:499 — "Needs::Tab \| Needs::TabOrWarning => self.has_its_tabs(seen, command),"; crates/mu-model/src/tab_commands.rs:75 — "self.front_tab(block) == shown.map(\|shown\| shown.tab)"; crates/mu-tui/tests/update.rs:5877 — "(Some("alpha/aria"), "[pages] \| all [bryn:Bob]", ""),"; crates/mu-model/tests/seen.rs:1118 — "assert_eq!(tab_names(&rig, "comms"), ["all", "[bryn:Bob]"]);"; crates/mu-model/tests/seen.rs:1137 — "assert_eq!(tab_names(&rig, "comms"), ["[all]", "chan-weather"]);"; crates/mu-model/tests/seen.rs:1031 — "assert_eq!(rig.changed(), [], "{command:?}");"; crates/mu-model/tests/seen.rs:1045 — "["all", "[chan-public]", "chan-weather"]" |  | 2 |
| The entry tab-send refuses with a reason | MET | crates/mu-model/src/tab_commands.rs:143 — ".find_shown(&world)"; crates/mu-model/src/commands.rs:382 — "&& let Err(reason) = self.reply_check(text)"; crates/mu-tui/src/update.rs:1643 — "if sent != Sent::Refused {"; crates/mu-model/tests/seen.rs:1189 — ""no world is named beta/bryn, so /tab-send sent nothing""; crates/mu-cli/tests/client.rs:6260 — "editor_rows(rows, 1)[0].starts_with(text)"; crates/mu-cli/tests/client.rs:6271 — "refused(&mut session, &mut client, "/tab-send hi", "tab all").await;"; crates/mu-cli/tests/client.rs:6286 — "r#"group = "player""#,"; crates/mu-cli/tests/client.rs:6310 — "refused(&mut session, &mut client, "/tab-send hi", "pages and talk").await;"; crates/mu-cli/tests/client.rs:6323 — "refused(&mut session, &mut client, "/tab-send hi", "names.reply").await;"; crates/mu-cli/tests/client.rs:6329 — "refused(&mut session, &mut client, "/tab-send", "tab-send needs").await;" |  | 2 |
| The entry tab-send needs the shown tab | MET | crates/mu-model/src/commands.rs:499 — "Needs::Tab \| Needs::TabOrWarning => self.has_its_tabs(seen, command),"; crates/mu-model/src/commands.rs:510 — "Needs::TabOrWarning => self.hint(Level::Warning, TAB_CHANGED),"; crates/mu-model/tests/seen.rs:1085 — "assert_eq!(rig.send_seen(&seen, "/tab-send hi"), Sent::Refused);"; crates/mu-model/tests/seen.rs:1150 — "assert_eq!(sends(&rig), [(BRYN.to_owned(), "page Bob=hi".to_owned())]);"; crates/mu-model/tests/seen.rs:1164 — "assert_eq!(rig.send_seen(&seen, "/tab-send hi"), Sent::Refused);"; crates/mu-model/tests/seen.rs:1169 — ""the tab on the screen changed first, so this command sent nothing"" |  | 2 |

## Coverage matrix

| scenario | covered by | status | verified | added |
|---|---|---|---|---|
| The layout changed before a step | crates/mu-model/tests/seen.rs: the_layout_changed_before_a_tab_step | covered | pass | 2 |
| Two steps from one snapshot | crates/mu-model/tests/seen.rs: two_tab_steps_from_one_snapshot | covered | pass | 2 |
| The first list between a command and its Enter | crates/mu-tui/tests/update.rs: the_first_list_between_a_command_and_its_enter | covered | pass | 2 |
| A click on a tab after a change of the current world | crates/mu-model/tests/seen.rs: a_click_on_a_tab_after_a_change_of_the_current_world | covered | pass | 2 |
| The pane of another world | crates/mu-model/tests/seen.rs: the_pane_of_another_world | covered | pass | 2 |
| The tab all | crates/mu-cli/tests/client.rs: a_reply_in_the_tab_all | covered | pass | 2 |
| No pane of persons | crates/mu-cli/tests/client.rs: a_reply_with_no_pane_of_persons | covered | pass | 2 |
| Two panes of persons | crates/mu-cli/tests/client.rs: a_reply_with_two_panes_of_persons | covered | pass | 2 |
| A world with no page form | crates/mu-cli/tests/client.rs: a_reply_on_a_world_with_no_page_form | covered | pass | 2 |
| No text | crates/mu-cli/tests/client.rs: a_reply_with_no_text | covered | pass | 2 |
| The world of the tab left the list | crates/mu-model/tests/seen.rs: the_world_of_the_tab_left_the_list | covered | pass | 2 |
| Another tab in front | crates/mu-model/tests/seen.rs: another_tab_in_front_before_a_reply | covered | pass | 2 |
| A reply after a change of the current world | crates/mu-model/tests/seen.rs: a_reply_after_a_change_of_the_current_world | covered | pass | 2 |
| A reply for the pane of another world | crates/mu-model/tests/seen.rs: a_reply_for_the_pane_of_another_world | covered | pass | 2 |

### Not run

None.

## Verification runs

- exit 0: `mise run check` (round 2)
- exit 0: `mise run lint:changes` (round 2)
- exit 0: `cargo nextest run -p mu-model --locked` (round 2)
- exit 0: `cargo nextest run -p mu-tui --test update --locked` (round 2)
- exit 0: `cargo nextest run -p mu-cli --test client --locked` (round 2)
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=a_reply_goes_to_the_world_of_the_tab)'` (round 2)
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=a_reply_in_the_tab_all)'` (round 2)
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=a_reply_with_no_pane_of_persons)'` (round 2)
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=a_reply_with_two_panes_of_persons)'` (round 2)
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=a_reply_on_a_world_with_no_page_form)'` (round 2)
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=a_reply_with_no_text)'` (round 2)
- exit 0: `cargo nextest run -p mu-model --test seen --locked -E 'test(=the_layout_changed_before_a_tab_step)'` (round 2)
- exit 0: `cargo nextest run -p mu-model --test seen --locked -E 'test(=two_tab_steps_from_one_snapshot)'` (round 2)
- exit 0: `cargo nextest run -p mu-model --test seen --locked -E 'test(=a_click_on_a_tab_after_a_change_of_the_current_world)'` (round 2)
- exit 0: `cargo nextest run -p mu-model --test seen --locked -E 'test(=the_pane_of_another_world)'` (round 2)
- exit 0: `cargo nextest run -p mu-model --test seen --locked -E 'test(=another_tab_in_front_before_a_reply)'` (round 2)
- exit 0: `cargo nextest run -p mu-model --test seen --locked -E 'test(=a_reply_after_a_change_of_the_current_world)'` (round 2)
- exit 0: `cargo nextest run -p mu-model --test seen --locked -E 'test(=a_reply_for_the_pane_of_another_world)'` (round 2)
- exit 0: `cargo nextest run -p mu-model --test seen --locked -E 'test(=the_world_of_the_tab_left_the_list)'` (round 2)
- exit 0: `cargo nextest run -p mu-tui --test update --locked -E 'test(=the_first_list_between_a_command_and_its_enter)'` (round 2)

## Dropped

None.

## Lens notes

- verify: In the_pane_of_another_world, the TabNext step alone proves the check. For the TabFront step, PaneTabs::show also refuses, because the pane of beta/bryn has no tab with that id. The test still fails without has_its_tabs, so this is no finding.
- verify: The read check of task 1.3 holds: the list in docs/src/content/docs/guides/layouts.md names the world of the tab that is no longer in the list of the worlds.
- verify: Task 3.2 says that a follow-up issue is open. The proposal names #926. This review reads local files only, so it did not check the issue or its label.

## Ledger

| id | first | last | severity | scope | consequence | location | disposition | basis | fixed_after | override | judge | claim |
|---|---|---|---|---|---|---|---|---|---|---|---|---|

## Reviewed files

| path | content | patch |
|---|---|---|
| .changes/unreleased/Fixed-20261227-091633.117.yaml | c60adae4319dafa7e102d94ad3e74bbd27fee68f | sha256:32d3794cb6b1b7818c5b613ffe5417a0432ecac9119facf7b27dcec67de15c30 |
| .changes/unreleased/Fixed-20261227-092727.966.yaml | 8751420a1c872e182a29a1dabc80de8c9f0a3e02 | sha256:98911799d10c618c507e36d1430e3b3cfa1144dfa03c6574354384e075c891b1 |
| crates/mu-cli/tests/client.rs | c2017a0faf291eb9fd08a724d512c0f5817266ec | sha256:538b6d7008837560cf1e4efbe6f71e8865005fce3bc53a91a901c4278fd9c2fe |
| crates/mu-model/src/commands.rs | e7e35f9e1e55c90b1e331d0e3c94ddad6bf373e3 | sha256:e108000fa651d3c5ca2aaa1cbb3327e631082b4b304a4fb497082f917d782de7 |
| crates/mu-model/src/tab_commands.rs | 00c48b881de6c7c4430679242cf027b10555f509 | sha256:bcbd57dd460d248af58c0dd1cc86efd19fd2fb3386760346a89d6277669319d2 |
| crates/mu-model/src/texts.rs | ceaf115b66bea9330ac8dfdf4ff597e484b7e020 | sha256:34be69068048c4ff7045c2f4b0e87b2a0d2798b49ff47a59e878d224ecc8c3d1 |
| crates/mu-model/tests/seen.rs | 44378b78c2a6251fbf3a93bffee4e1253ff60465 | sha256:9986b2d7d2cc6253b03dd366369f592a2074e48d40960c8cd7b2c347133ae6f0 |
| crates/mu-tui/tests/update.rs | 9fdcf214f173dc3b7b052e71dc665ce3ac09c4a5 | sha256:e559f0cb98052df841c0a05d59c1059c15c7087a7b57917807a70c7370b905d2 |
| docs/src/content/docs/guides/layouts.md | 69bbc4cf20fdd2b1946dcd2c1eaf35688b085a49 | sha256:4c6aa526be46f10c9567fb21e6cc108020e4fdad8a57d192dc53eba087786365 |
| openspec/changes/tab-step-after-first-list/.openspec.yaml | 84308f6baa2cf4c50bf13f101b276492dddad398 |  |
| openspec/changes/tab-step-after-first-list/clarify.md | db779d7a2423b572e9640d4dfd302262d4612364 |  |
| openspec/changes/tab-step-after-first-list/design.md | b50d236e66dcf5f72c0c87fd1c22624c2fe140a2 |  |
| openspec/changes/tab-step-after-first-list/explore.md | dc7572e4ef893875c3d4955124528c6e658f91d1 |  |
| openspec/changes/tab-step-after-first-list/proposal.md | 1e64c42b193760ec8a0f8bb803b2804b3fc1a09a |  |
| openspec/changes/tab-step-after-first-list/specs/client-model/spec.md | c08956a26f8d7e87f652750234875e749ca78efc |  |
| openspec/changes/tab-step-after-first-list/tasks.md | sha256:8305aefb0313c9d5a7a29254ffc305c77185d5f4d663c6a6ac21c6719688e7ad |  |
| openspec/review.json | absent |  |

## Plan review (2026-12-27)

Verdict approve at head 7887427ce25700ab6c89cfedeaa8864070e6cc16.

### Findings

| id | lens | severity | scope | claim | evidence | action | mark | judge | consequence |
|---|---|---|---|---|---|---|---|---|---|

### Coverage matrix

| scenario | covered by | status | verified | added |
|---|---|---|---|---|

### Not run

Plan phase: no verification runs.
