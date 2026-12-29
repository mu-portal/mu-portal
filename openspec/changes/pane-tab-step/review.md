---
verdict: approve-with-notes
phase: plan
reviewed_at: 2026-12-29T20:48:56+00:00
head: 39b4f67bd50c1bae0eedf968fc2c318d01d3ae70
round: 1
next_id: 8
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
| Step the tabs of a named pane, forward and back. `pane-tab-next` takes the name of a pane as an optional argument. | goal | A tab step takes the name of a pane; A tab step with a name that has no tabs in front gives a warning; The entries of a pane tab are in the group Blocks |
| A new entry `pane-tab-prev` steps to the tab before, with the same argument. | goal | The entry pane-tab-prev shows the tab before; A tab step takes the name of a pane; A step of a tab needs the shown tab; The entries of a pane tab are in the group Blocks |
| A key can run each entry for a named pane, so that one pair of keys steps `dm` and another pair steps `chat`. | goal | A tab step takes the name of a pane |
| Each entry gets a default key (issue 980, with the entry names of `key-arguments`). | goal | The single keys of the tab step; The default sequences of the panes |
| `pane-tab-next` takes the name of a pane as an optional argument, such as `/pane-tab-next dm`. | what-changes | A tab step takes the name of a pane; The entries of a pane tab are in the group Blocks |
| A new entry, `pane-tab-prev`, steps to the tab before, with the same optional argument. | what-changes | The entry pane-tab-prev shows the tab before; A tab step takes the name of a pane; A step of a tab needs the shown tab; The entries of a pane tab are in the group Blocks |
| If the pane with the scroll keys has tabs, a step with no name takes that pane. In each other case it takes the first pane with tabs, as today. | what-changes | The entry pane-tab-next shows the next tab; The entry pane-tab-prev shows the tab before; A command says which pane has the scroll keys |
| New default keys: `alt+period` and `leader t n` for `pane-tab-next`, `alt+,` and `leader t p` for `pane-tab-prev`. | what-changes | The single keys of the tab step; The default sequences of the panes |
| A step for a named pane that has no tabs in front changes nothing and gives a warning with the reason. | what-changes | A tab step with a name that has no tabs in front gives a warning |
| Each command of a client says which block has the scroll keys. This is a new field of the interface of the client model, which the later Mac app fills too. | what-changes | A command says which pane has the scroll keys |

## Findings

| id | lens | severity | scope | claim | evidence | action | mark | judge | consequence |
|---|---|---|---|---|---|---|---|---|---|
| R-1 | plan-approach | should-fix | in-change | D2 calls `Model::shown` a new method, but `Model` already has a method `shown` in the same file with another signature and three callers. Task 3.1 as written does not compile. | design.md > D2: `Seen` says which block has the scroll keys — "The terminal client fills the field in one new method, `Model::shown` in `crates/mu-tui/src/model.rs`" | Give the new method a free name, such as `Model::seen_now`, in D2, in the risk on the layout solve, in Reuse and in task 3.1. |  | severity? blocker 0.78 | next-change |
| R-2 | plan-edges | should-fix | in-change | No planned test tells whether the check of the shown tabs reads the pane that the step takes. Each planned step gives a shown value that already names each pane with tabs, so the check of the named panes hides a check that still reads the first pane. | design.md > D3: One function chooses the pane — "`has_its_tabs` and the step both call it." | Add to task 2.1 a test in `crates/mu-model/tests/seen.rs`, beside `a_reply_with_a_seen_from_before_the_first_tab`, with the panes `chat` and `dm`. First case: `chat` has a tab in the shown value, and the first line of `dm` comes after it. `TabNext` and `TabPrev` for `dm`, by the name and by the field `scroll`, change no tab and give no warning. Second case: the first line of `chat` comes after the shown value, and `dm` is as shown. A step of `dm` runs. Make sure that the test fails for a `has_its_tabs` that takes the first of `grouped_blocks`. |  |  | false-test |
| R-3 | plan-edges | should-fix | in-change | No planned test has the scroll keys at a stack whose block in front differs from the block that `scroll-next` stored or from the block of the world. A `Model::shown` that gives `scroll_block` or the world block passes each planned test and steps the wrong pane. | specs/client-model/spec.md > Requirement: A command says which pane has the scroll keys — "a client SHALL give the block in front of its pane that has the scroll keys, or none" | Add to task 3.1 a test in `crates/mu-tui/tests/update.rs` with the lines `output`, `editor below main`, `output as chat right of main` and `output as dm with main`, a `group` for `chat` and `dm`, and `dm` brought to the front with `/pane-next`. The pane of the world has the scroll keys by default. `/pane-tab-next` steps `dm`, and `chat` keeps the tab `all`. Add a second case where `scroll-next` chose a stack and `/pane-next` then changed its block in front. |  |  | wrong-behaviour |
| R-4 | plan-fit | should-fix | in-change | Model::shown would compute the block in front of the scroll-key pane again. The scroll function of update.rs already does it, and the design does not name that block. | design.md > D2: `Seen` says which block has the scroll keys — "from `scroll_place` and `front` of `crates/mu-tui/src/geometry.rs`. `Model::run` and the send of the editor both call it" | In D2, `## Reuse` and task 3.1, move lines 1585 to 1587 of update.rs into one function, such as geometry::scroll_front(model). Call it from scroll and from Model::shown. |  |  | drift |
| R-5 | plan-fit | should-fix | in-change | step_block must tell whether a named block is behind its stack. That test is a local closure of grouped_blocks, and the design does not say to share it. | design.md > D3: One function chooses the pane — "A block that is not in front of its stack is `behind another block`." | In D3, `## Reuse` and task 2.1, turn the closure `behind` into a method of State in tab_commands.rs. Call it from grouped_blocks and from step_block. |  |  | drift |
| R-6 | plan-edges | suggestion | in-change | I2 is a round trip for each number of tabs, but its test names only the counts 1, 2 and 33, and no tab in front at the start. The two wraps, from the last tab and from the tab `all`, are the edges of the index. | design.md > Invariants — "A step forward and then a step back in the same pane give the tab of before, for each number of tabs." | Write `a_step_and_a_step_back` with `proptest`, which `crates/mu-model` has, over a count of 1 to 33 tabs and each tab in front at the start, in both orders of the two steps. `crates/mu-model/tests/history.rs` is an example. Or let the test of the three counts start at each tab. |  |  |  |
| R-7 | plan-edges | suggestion | in-change | No scenario and no line of Not covered names a step with no name after the block in front of the scroll pane changed in the core. The layout id does not change with the front of a stack, so the step goes to the first pane with tabs, which is not the pane that the user saw. | design.md > D3: One function chooses the pane — "In each other case, it takes the first of `grouped_blocks`." | Add a line to `## Not covered` of `design.md`: with two commands from one snapshot, such as `pane-next` and then `pane-tab-next`, the second one takes the first pane with tabs. The terminal client takes a new snapshot after each command, so only a client that does not is affected. |  | severity? should-fix 0.60 |  |

## Repeats

None.

## Accepted

None.

## Rounds

| round | phase | kind | head | digest | specs | verdict | new | repeats | regressions | resolved | decision |
|---|---|---|---|---|---|---|---|---|---|---|---|
| 1 | plan | pass | 39b4f67bd50c1bae0eedf968fc2c318d01d3ae70 | 0fb8187c72559f003bddec429ecb0233932c9b5ca8c1daacedbb8bc0f1acbf0e | 003c65412ebb | approve-with-notes | 7 | 0 | 0 | 0 |  |

## Judge

judge: 14 questions, 0.001 USD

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

- plan-approach: The last risk of design.md says that each key press solves the layout. `dispatch_key` in crates/mu-tui/src/update.rs does not solve it for an ordinary key. Each frame does, so the conclusion on the cost still holds.
- plan-edges: I1: A tab step changes the tab in front of at most one pane \| enforced at crates/mu-model/src/tab_commands.rs \| boundary test a_step_of_the_second_pane, which reads both panes
- plan-edges: I2: A step forward and then a step back give the tab of before \| enforced at crates/mu-model/src/state/tabs.rs \| boundary test a_step_and_a_step_back with 1, 2 and 33 tabs; the start tab is not stated (ped-3)
- plan-edges: I3: A step with a name never steps a pane of another name \| enforced at crates/mu-model/src/tab_commands.rs \| boundary test a_name_with_no_tabs_in_front, and the scenario tests of the warnings in crates/mu-tui/tests/update.rs, whose THEN says that no tab changes
- plan-edges: I4: A typed command and a key give the same block of the scroll keys \| enforced at crates/mu-tui/src/model.rs \| boundary test a_key_and_a_typed_step_take_the_pane_with_the_scroll_keys; the stack case has none (ped-2)
- plan-edges: I5: The entry names and the registry agree on the argument \| enforced at crates/mu-config/src/entries.rs \| boundary test the_entry_table_matches_the_registry, which compares the whole tables and tells an optional argument from none
- plan-edges: I6: The check of the shown tabs reads the pane that the step takes \| enforced at step_block in crates/mu-model/src/tab_commands.rs \| boundary test none (ped-1)
- plan-edges: I7: Before the tab all comes the last tab \| enforced at PaneTabs::step in crates/mu-model/src/state/tabs.rs \| boundary test step_back_through_the_tabs and a_step_back_with_only_the_tab_all
- plan-edges: I8: A step with no name and no pane with tabs changes nothing and warns \| enforced at step_block \| boundary test a_step_back_with_no_pane_with_a_group and the existing no_pane_with_a_group
- plan-edges: I9: A step with a name does not move the scroll keys \| enforced by the absence of a write of scroll_block \| boundary test another_pane_has_the_scroll_keys, which reads the reverse style
- plan-edges: No blocker: each scenario of the four delta specs has a covering task whose named or existing test can prove its THEN step.
- plan-edges: No enforcement script exists for these invariants, so no probe ran.
- plan-edges: The registry test tells an optional argument from none, and does not compare its kind. So the kind ArgKind::Block, and with it the completion of block names, rests on review.
- plan-fit: draw_scroll_title at crates/mu-tui/src/view.rs:768 also takes scroll_place and then front. It needs the pane and filters on its title, so pfi-1 does not ask to change it.
- plan-fit: The other rows of `## Reuse` name the closest pattern. No row of the library-preference table adds a finding, and the design adds no crate and no tool.

## Ledger

| id | first | last | severity | scope | consequence | location | disposition | basis | fixed_after | override | judge | claim |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| R-1 | 1 | 1 | should-fix | in-change | next-change | ["artifact",["design.md","D2: `Seen` says which block has the scroll keys"],"The terminal client fills the field in one new method, `Model::shown` in `crates/mu-tui/src/model.rs`"] | fixed | 0edad987336a6c9265bdecec6e3fb4406f83f247 | 1 |  | severity? blocker 0.78 | D2 calls `Model::shown` a new method, but `Model` already has a method `shown` in the same file with another signature and three callers. Task 3.1 as written does not compile. |
| R-2 | 1 | 1 | should-fix | in-change | false-test | ["artifact",["design.md","D3: One function chooses the pane"],"`has_its_tabs` and the step both call it."] | fixed | 0edad987336a6c9265bdecec6e3fb4406f83f247 | 1 |  |  | No planned test tells whether the check of the shown tabs reads the pane that the step takes. Each planned step gives a shown value that already names each pane with tabs, so the check of the named panes hides a check that still reads the first pane. |
| R-3 | 1 | 1 | should-fix | in-change | wrong-behaviour | ["artifact",["specs/client-model/spec.md","Requirement: A command says which pane has the scroll keys"],"a client SHALL give the block in front of its pane that has the scroll keys, or none"] | fixed | 0edad987336a6c9265bdecec6e3fb4406f83f247 | 1 |  |  | No planned test has the scroll keys at a stack whose block in front differs from the block that `scroll-next` stored or from the block of the world. A `Model::shown` that gives `scroll_block` or the world block passes each planned test and steps the wrong pane. |
| R-4 | 1 | 1 | should-fix | in-change | drift | ["artifact",["design.md","D2: `Seen` says which block has the scroll keys"],"from `scroll_place` and `front` of `crates/mu-tui/src/geometry.rs`. `Model::run` and the send of the editor both call it"] | fixed | 0edad987336a6c9265bdecec6e3fb4406f83f247 | 1 |  |  | Model::shown would compute the block in front of the scroll-key pane again. The scroll function of update.rs already does it, and the design does not name that block. |
| R-5 | 1 | 1 | should-fix | in-change | drift | ["artifact",["design.md","D3: One function chooses the pane"],"A block that is not in front of its stack is `behind another block`."] | fixed | 0edad987336a6c9265bdecec6e3fb4406f83f247 | 1 |  |  | step_block must tell whether a named block is behind its stack. That test is a local closure of grouped_blocks, and the design does not say to share it. |
| R-6 | 1 | 1 | suggestion | in-change |  | ["artifact",["design.md","Invariants"],"A step forward and then a step back in the same pane give the tab of before, for each number of tabs."] | fixed | 0edad987336a6c9265bdecec6e3fb4406f83f247 | 1 |  |  | I2 is a round trip for each number of tabs, but its test names only the counts 1, 2 and 33, and no tab in front at the start. The two wraps, from the last tab and from the tab `all`, are the edges of the index. |
| R-7 | 1 | 1 | suggestion | in-change |  | ["artifact",["design.md","D3: One function chooses the pane"],"In each other case, it takes the first of `grouped_blocks`."] | fixed | 0edad987336a6c9265bdecec6e3fb4406f83f247 | 1 |  | severity? should-fix 0.60 | No scenario and no line of Not covered names a step with no name after the block in front of the scroll pane changed in the core. The layout id does not change with the front of a stack, so the step goes to the first pane with tabs, which is not the pane that the user saw. |

## Reviewed files

| path | content | patch |
|---|---|---|
| openspec/changes/pane-tab-step/.openspec.yaml | 27823d55788c7d24b8f913e8e7f1a5087d28795d |  |
| openspec/changes/pane-tab-step/clarify.md | 631af623a89cd7566a0ead847991afa918be59dd |  |
| openspec/changes/pane-tab-step/design.md | b225fa205e91a101961dfcd948d172059a36fac8 |  |
| openspec/changes/pane-tab-step/explore.md | 34321277483130b3095f9aec01273d465836f9a9 |  |
| openspec/changes/pane-tab-step/proposal.md | a6ef52e2dce7c5547df4c638c34e0a7608db4abc |  |
| openspec/changes/pane-tab-step/specs/client-commands/spec.md | e2b47fe4362797b4cc5fee9ff63321ab4eb797d5 |  |
| openspec/changes/pane-tab-step/specs/client-model/spec.md | c86ec90897f01b25767ea499bbd0d34abf97734a |  |
| openspec/changes/pane-tab-step/specs/key-sequences/spec.md | b8cc9214035b7437ebb320a7c42bc96fe58b3114 |  |
| openspec/changes/pane-tab-step/specs/layout-editing/spec.md | 047be89c3a69f994e1d9072993d1e318ceeac183 |  |
| openspec/changes/pane-tab-step/tasks.md | sha256:2f39f8e779663cd7bd6dac0b495e82841981f9b7e3b5c081666b77bac7611e8c |  |
